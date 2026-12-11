use rusqlite::{params, Connection};
use std::collections::{HashMap, HashSet};

use crate::models::{
    ContextAdjustment, ContextMode, Direction, SensitiveTerm, TermDomainMeaning,
};

const TECH_SIGNALS: &[&str] = &[
    "git", "branch", "commit", "merge", "pull", "push", "deploy", "server", "api", "database",
    "sql", "bug", "code", "thread", "cpu", "cache", "build", "compile", "pipeline", "docker",
    "linux", "kernel", "node", "queue", "stack", "token", "endpoint", "frontend", "backend",
    "mã nguồn", "máy chủ", "triển khai", "nhánh", "lỗi", "cơ sở dữ liệu", "lập trình", "phần mềm",
    "luồng", "bộ nhớ đệm", "biên dịch",
];

const FINANCE_SIGNALS: &[&str] = &[
    "bank", "interest", "rate", "loan", "bond", "stock", "share", "margin", "yield", "capital",
    "asset", "liability", "balance", "credit", "debit", "deposit", "withdraw", "invoice", "audit",
    "portfolio", "dividend", "equity", "ngân hàng", "lãi suất", "trái phiếu", "cổ phiếu",
    "tín dụng", "số dư", "tỷ giá", "vốn", "kiểm toán", "hóa đơn", "ký quỹ", "cổ tức",
];

const BUSINESS_SIGNALS: &[&str] = &[
    "meeting", "deadline", "schedule", "deliverable", "client", "partner", "proposal", "contract",
    "email", "regards", "sincerely", "dear", "pitch", "stakeholder", "quarter", "agenda",
    "kính gửi", "trân trọng", "hợp đồng", "đối tác", "khách hàng", "cuộc họp", "bàn giao",
    "tiến độ", "báo cáo", "công ty", "chi nhánh", "văn phòng",
];

const ACADEMIC_SIGNALS: &[&str] = &[
    "research", "study", "paper", "journal", "hypothesis", "experiment", "sample", "bias",
    "methodology", "conclusion", "evidence", "analysis", "statistical", "theory", "cite",
    "nghiên cứu", "bài báo", "thí nghiệm", "giả thuyết", "phương pháp", "kết luận", "thống kê",
    "luận văn", "học thuật", "mẫu thử",
];

const CASUAL_SIGNALS: &[&str] = &[
    "river", "grass", "tree", "park", "weather", "dinner", "coffee", "friend", "movie", "game",
    "weekend", "hey", "hi", "guys", "awesome", "cool", "bờ sông", "cây", "cà phê", "bạn bè",
    "cuối tuần", "đi chơi", "nhé", "nha", "cậu", "mình",
];

/// Tự động suy đoán ngữ cảnh phù hợp nhất từ câu đầu vào.
pub fn infer_context(text: &str, direction: Direction, dict_conn: Option<&Connection>) -> ContextMode {
    let lower = text.to_lowercase();
    let mut scores: HashMap<&'static str, i32> = HashMap::new();

    for sig in TECH_SIGNALS {
        if contains_word_or_phrase(&lower, sig) {
            *scores.entry("tech").or_insert(0) += 3;
        }
    }
    for sig in FINANCE_SIGNALS {
        if contains_word_or_phrase(&lower, sig) {
            *scores.entry("finance").or_insert(0) += 3;
        }
    }
    for sig in BUSINESS_SIGNALS {
        if contains_word_or_phrase(&lower, sig) {
            *scores.entry("business").or_insert(0) += 2;
        }
    }
    for sig in ACADEMIC_SIGNALS {
        if contains_word_or_phrase(&lower, sig) {
            *scores.entry("academic").or_insert(0) += 3;
        }
    }
    for sig in CASUAL_SIGNALS {
        if contains_word_or_phrase(&lower, sig) {
            *scores.entry("casual").or_insert(0) += 2;
        }
    }

    // Cộng điểm từ bảng domain_terms trong SQLite
    if let Some(conn) = dict_conn {
        let words: Vec<String> = lower
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| w.len() >= 3)
            .map(|w| w.to_string())
            .take(24)
            .collect();
        for w in words {
            if let Ok(mut stmt) = conn.prepare_cached(
                "SELECT DISTINCT domain FROM domain_terms WHERE direction = ?1 AND source_lower = ?2",
            ) {
                if let Ok(rows) = stmt.query_map(params![direction.as_str(), w], |r| r.get::<_, String>(0)) {
                    let doms: Vec<String> = rows.flatten().collect();
                    // Chỉ cộng mạnh nếu từ đó thuộc 1 lĩnh vực chuyên biệt (không phải từ mơ hồ ở cả 4 lĩnh vực)
                    if doms.len() == 1 {
                        let d = doms[0].as_str();
                        let key = match d {
                            "tech" => Some("tech"),
                            "finance" => Some("finance"),
                            "business" => Some("business"),
                            "academic" => Some("academic"),
                            "casual" => Some("casual"),
                            _ => None,
                        };
                        if let Some(k) = key {
                            *scores.entry(k).or_insert(0) += 2;
                        }
                    }
                }
            }
        }
    }

    let best = scores
        .into_iter()
        .max_by_key(|(_, v)| *v)
        .filter(|(_, v)| *v > 0)
        .map(|(k, _)| k);

    match best {
        Some("tech") => ContextMode::Tech,
        Some("finance") => ContextMode::Finance,
        Some("business") => ContextMode::Business,
        Some("academic") => ContextMode::Academic,
        _ => ContextMode::Casual,
    }
}

/// Tạo tiền tố ngữ cảnh gửi kèm tới engine dịch miễn phí để NMT tự chọn đúng nghĩa trong ngữ cảnh.
pub fn build_context_frame(
    text: &str,
    direction: Direction,
    ctx: ContextMode,
) -> Option<(String, &'static str)> {
    let word_count = text.split_whitespace().count();
    if word_count == 0 {
        return None;
    }

    match (direction, ctx) {
        (Direction::EnVi, ContextMode::Tech) => Some((
            format!("In software engineering: {text}"),
            "Trong kỹ thuật phần mềm:",
        )),
        (Direction::EnVi, ContextMode::Finance) => Some((
            format!("In banking and finance: {text}"),
            "Trong ngân hàng và tài chính:",
        )),
        (Direction::EnVi, ContextMode::Business) => Some((
            format!("In a formal business email: {text}"),
            "Trong email công việc:",
        )),
        (Direction::EnVi, ContextMode::Academic) => Some((
            format!("In an academic research paper: {text}"),
            "Trong bài nghiên cứu học thuật:",
        )),
        (Direction::ViEn, ContextMode::Tech) => Some((
            format!("Trong kỹ thuật phần mềm: {text}"),
            "In software engineering:",
        )),
        (Direction::ViEn, ContextMode::Finance) => Some((
            format!("Trong ngân hàng và tài chính: {text}"),
            "In banking and finance:",
        )),
        (Direction::ViEn, ContextMode::Business) => Some((
            format!("Trong email công việc trang trọng: {text}"),
            "In a formal business email:",
        )),
        (Direction::ViEn, ContextMode::Academic) => Some((
            format!("Trong bài nghiên cứu học thuật: {text}"),
            "In an academic research paper:",
        )),
        _ => None,
    }
}

/// Bóc tiền tố khung ngữ cảnh sau khi nhận kết quả dịch.
pub fn unwrap_framed_translation(raw: &str, _expected_prefix: &str) -> Option<String> {
    let trimmed = raw.trim();
    if let Some((_, rest)) = trimmed.split_once(':') {
        let cleaned = rest.trim();
        if !cleaned.is_empty() && cleaned.len() >= 2 {
            return Some(cleaned.to_string());
        }
    }
    None
}

/// Quét tất cả các từ/cụm từ đa nghĩa trong câu gốc xuất hiện ở >= 2 ngữ cảnh khác nhau trong DB.
pub fn analyze_sensitive_terms(
    source_text: &str,
    direction: Direction,
    active_ctx: ContextMode,
    dict_conn: Option<&Connection>,
) -> Vec<SensitiveTerm> {
    let Some(conn) = dict_conn else {
        return Vec::new();
    };

    let active_dom = active_ctx.as_str();
    let mut results = Vec::new();
    let mut seen_terms: HashSet<String> = HashSet::new();

    // Tách token giữ nguyên char offset để UI highlight chuẩn xác
    let mut char_pos = 0usize;
    let chars: Vec<char> = source_text.chars().collect();
    while char_pos < chars.len() {
        if !chars[char_pos].is_alphanumeric() {
            char_pos += 1;
            continue;
        }
        let start = char_pos;
        while char_pos < chars.len() && (chars[char_pos].is_alphanumeric() || chars[char_pos] == '\'') {
            char_pos += 1;
        }
        let end = char_pos;
        let token: String = chars[start..end].iter().collect();
        let token_lower = token.to_lowercase();
        if token_lower.len() < 2 || seen_terms.contains(&token_lower) {
            continue;
        }

        // Thử chuẩn hóa hậu tố đơn giản của tiếng Anh nếu không khớp nguyên dạng
        let candidates = candidate_lemmas(&token_lower);
        let mut found_meanings: Vec<TermDomainMeaning> = Vec::new();

        for cand in candidates {
            if let Ok(mut stmt) = conn.prepare_cached(
                "SELECT domain, target_term, note FROM domain_terms WHERE direction = ?1 AND source_lower = ?2 ORDER BY domain ASC",
            ) {
                if let Ok(rows) = stmt.query_map(params![direction.as_str(), cand], |r| {
                    Ok(TermDomainMeaning {
                        domain: r.get(0)?,
                        meaning: r.get(1)?,
                        note: r.get(2)?,
                    })
                }) {
                    for m in rows.flatten() {
                        if !found_meanings.iter().any(|x| x.domain == m.domain && x.meaning == m.meaning) {
                            found_meanings.push(m);
                        }
                    }
                }
            }
            if !found_meanings.is_empty() {
                break;
            }
        }

        // Chỉ coi là từ nhạy ngữ cảnh nếu có >= 2 lĩnh vực khác nhau
        let distinct_domains: HashSet<&str> = found_meanings.iter().map(|m| m.domain.as_str()).collect();
        if distinct_domains.len() >= 2 {
            seen_terms.insert(token_lower);
            let active_item = found_meanings
                .iter()
                .find(|m| m.domain == active_dom)
                .or_else(|| found_meanings.first())
                .cloned();
            if let Some(active) = active_item {
                let others: Vec<TermDomainMeaning> = found_meanings
                    .into_iter()
                    .filter(|m| !(m.domain == active.domain && m.meaning == active.meaning))
                    .collect();
                results.push(SensitiveTerm {
                    term: token,
                    start_char: start,
                    end_char: end,
                    active_domain: active.domain,
                    active_meaning: active.meaning,
                    other_meanings: others,
                });
            }
        }
    }

    results
}

/// Áp dụng hậu xử lý hiệu chỉnh thuật ngữ theo ngữ cảnh và sắc thái văn phong (không cần AI).
pub fn apply_context_post_processing(
    source_text: &str,
    raw_translation: &str,
    direction: Direction,
    ctx: ContextMode,
    sensitive_terms: &[SensitiveTerm],
) -> (String, Vec<ContextAdjustment>, Vec<String>) {
    let mut text = raw_translation.trim().to_string();
    let mut adjustments = Vec::new();
    let mut register_notes = Vec::new();
    let active_dom = ctx.as_str();

    // 1. Disambiguation Pass: Nếu bản dịch thô chứa nghĩa thuộc domain khác, thay sang nghĩa đúng của domain đang chọn
    for st in sensitive_terms {
        if st.active_domain != active_dom {
            continue;
        }
        let target_clean = strip_paren_annotation(&st.active_meaning);
        if target_clean.is_empty() {
            continue;
        }
        let target_lower = target_clean.to_lowercase();
        let text_lower = text.to_lowercase();

        // Gom các nghĩa của domain khác và sắp xếp từ dài -> ngắn để ưu tiên bắt cụm như "chi nhánh" trước "nhánh"
        let mut variants: Vec<(&str, &str)> = Vec::new();
        for other in &st.other_meanings {
            let other_clean = strip_paren_annotation(&other.meaning);
            for variant in other_clean.split('/') {
                let v = variant.trim();
                if v.len() >= 2 && !v.eq_ignore_ascii_case(target_clean) {
                    variants.push((other.domain.as_str(), v));
                }
            }
        }
        variants.sort_by(|a, b| b.1.len().cmp(&a.1.len()));

        let has_longer_wrong_variant = variants.iter().any(|(_, v)| {
            let vl = v.to_lowercase();
            vl.len() > target_lower.len() && contains_word_or_phrase(&text_lower, &vl)
        });

        // Nếu bản dịch đã chứa đúng thuật ngữ và không vướng nghĩa sai dài hơn (vd "chi nhánh" chứa "nhánh"), bỏ qua
        if !has_longer_wrong_variant && contains_word_or_phrase(&text_lower, &target_lower) {
            continue;
        }

        // Tìm xem bản dịch thô có bị rơi vào nghĩa của một domain khác không
        for (other_dom, v) in variants {
            let vl = v.to_lowercase();
            // Tránh thay thế ngược nếu từ đúng đang tồn tại chứa cụm ngắn hơn này
            if target_lower.contains(&vl) && contains_word_or_phrase(&text_lower, &target_lower) {
                continue;
            }
            if let Some(updated) = replace_phrase_case_preserving(&text, v, target_clean) {
                text = updated;
                adjustments.push(ContextAdjustment {
                    source_term: st.term.clone(),
                    chosen_translation: target_clean.to_string(),
                    domain: active_dom.to_string(),
                    reason: format!(
                        "Đã đổi từ nghĩa \"{}\" ({}) sang \"{}\" cho ngữ cảnh {}",
                        v,
                        domain_label_vi(other_dom),
                        target_clean,
                        ctx.label_vi()
                    ),
                });
                break;
            }
        }
    }

    // 2. Pragmatic Register Pass: Điều chỉnh văn phong theo đúng chiều & ngữ cảnh
    match direction {
        Direction::EnVi => apply_vi_register(&mut text, source_text, ctx, &mut register_notes),
        Direction::ViEn => apply_en_register(&mut text, ctx, &mut register_notes),
    }

    (text, adjustments, register_notes)
}

fn apply_vi_register(
    text: &mut String,
    source_text: &str,
    ctx: ContextMode,
    notes: &mut Vec<String>,
) {
    let src_lower = source_text.to_lowercase();
    match ctx {
        ContextMode::Business => {
            let replacements = [
                ("Làm ơn ", "Vui lòng "),
                ("làm ơn ", "vui lòng "),
                ("Hãy ", "Vui lòng "),
                ("Cảm ơn nhiều", "Xin chân thành cảm ơn"),
                ("Chào bạn", "Kính chào anh/chị"),
                ("Gửi bạn", "Kính gửi anh/chị"),
                ("bạn có thể", "anh/chị vui lòng"),
                ("Bạn có thể", "Anh/chị vui lòng"),
            ];
            let mut changed = false;
            for (from, to) in replacements {
                if text.contains(from) {
                    *text = text.replace(from, to);
                    changed = true;
                }
            }
            if changed {
                notes.push("Áp dụng văn phong công sở lịch sự (anh/chị, vui lòng)".to_string());
            } else {
                notes.push("Giữ cấu trúc rõ ràng, trang trọng cho giao tiếp công việc".to_string());
            }
        }
        ContextMode::Casual => {
            let replacements = [
                ("Xin chân thành cảm ơn", "Cảm ơn nhiều nhé"),
                ("Kính gửi", "Chào"),
                ("Quý vị", "bạn"),
                ("quý vị", "bạn"),
                ("Vui lòng ", "Nhờ bạn "),
                ("vui lòng ", "nhờ bạn "),
            ];
            let mut changed = false;
            for (from, to) in replacements {
                if text.contains(from) {
                    *text = text.replace(from, to);
                    changed = true;
                }
            }
            if changed {
                notes.push("Chuyển sang sắc thái tự nhiên, gần gũi đời thường".to_string());
            }
        }
        ContextMode::Tech => {
            let mut changed = false;
            let tech_fixes = [
                ("lỗi côn trùng", "lỗi phần mềm"),
                ("con bọ", "lỗi (bug)"),
                ("nhân viên phục vụ", "máy chủ"),
                ("chủ đề thực thi", "luồng thực thi"),
                ("hàng đợi chờ", "hàng đợi"),
            ];
            for (from, to) in tech_fixes {
                if let Some(updated) = replace_phrase_case_preserving(text, from, to) {
                    *text = updated;
                    changed = true;
                }
            }
            if src_lower.contains("pull") && !text.to_lowercase().contains("kéo mã") {
                if let Some(updated) = replace_phrase_case_preserving(text, "kéo", "kéo (pull)") {
                    *text = updated;
                    changed = true;
                }
            }
            if changed {
                notes.push("Chuẩn hóa thuật ngữ kỹ thuật phần mềm / CNTT".to_string());
            } else {
                notes.push("Ưu tiên thuật ngữ chuyên ngành kỹ thuật / CNTT".to_string());
            }
        }
        ContextMode::Finance => {
            notes.push("Ưu tiên thuật ngữ chuẩn tài chính, ngân hàng và đầu tư".to_string());
        }
        ContextMode::Academic => {
            let academic_fixes = [
                ("chỉ ra rằng", "cho thấy"),
                ("nói rằng", "nhận định rằng"),
                ("rất nhiều", "đáng kể"),
                ("tìm ra", "xác định được"),
            ];
            for (from, to) in academic_fixes {
                if let Some(updated) = replace_phrase_case_preserving(text, from, to) {
                    *text = updated;
                }
            }
            notes.push("Văn phong khách quan, chuẩn mực nghiên cứu học thuật".to_string());
        }
        ContextMode::Auto => {}
    }
}

fn apply_en_register(text: &mut String, ctx: ContextMode, notes: &mut Vec<String>) {
    match ctx {
        ContextMode::Business => {
            let formal_map = [
                ("don't", "do not"),
                ("can't", "cannot"),
                ("won't", "will not"),
                ("I'm", "I am"),
                ("we're", "we are"),
                ("you're", "you are"),
                ("it's", "it is"),
                ("let's", "let us"),
                ("fix", "resolve"),
                ("help", "assist"),
                ("ask for", "request"),
                ("talk about", "discuss"),
            ];
            let mut changed = false;
            for (from, to) in formal_map {
                if let Some(updated) = replace_phrase_case_preserving(text, from, to) {
                    *text = updated;
                    changed = true;
                }
            }
            if changed {
                notes.push("Expanded contractions and elevated vocabulary for formal business use".to_string());
            } else {
                notes.push("Văn phong tiếng Anh công sở trang trọng, không viết tắt".to_string());
            }
        }
        ContextMode::Casual => {
            let casual_map = [
                ("do not", "don't"),
                ("cannot", "can't"),
                ("will not", "won't"),
                ("I am", "I'm"),
                ("we are", "we're"),
                ("you are", "you're"),
                ("it is", "it's"),
                ("assist", "help"),
                ("resolve", "fix"),
            ];
            for (from, to) in casual_map {
                if let Some(updated) = replace_phrase_case_preserving(text, from, to) {
                    *text = updated;
                }
            }
            notes.push("Dùng dạng rút gọn tự nhiên trong giao tiếp hàng ngày".to_string());
        }
        ContextMode::Academic => {
            let academic_map = [
                ("don't", "do not"),
                ("can't", "cannot"),
                ("it's", "it is"),
                ("a lot of", "considerable"),
                ("find out", "determine"),
                ("look at", "examine"),
                ("show", "demonstrate"),
                ("big", "significant"),
            ];
            for (from, to) in academic_map {
                if let Some(updated) = replace_phrase_case_preserving(text, from, to) {
                    *text = updated;
                }
            }
            notes.push("Nâng cấp từ vựng theo văn phong bài báo khoa học".to_string());
        }
        ContextMode::Tech => {
            notes.push("Ưu tiên thuật ngữ kỹ thuật & phần mềm chuẩn xác".to_string());
        }
        ContextMode::Finance => {
            notes.push("Ưu tiên thuật ngữ tài chính & ngân hàng chuẩn xác".to_string());
        }
        ContextMode::Auto => {}
    }
}

/// Dịch offline dự phòng khi mất Internet dựa trên bảng `domain_terms` + `entries`/`senses`.
pub fn offline_context_translate(
    source_text: &str,
    direction: Direction,
    ctx: ContextMode,
    conn: &Connection,
) -> String {
    let words: Vec<&str> = source_text.split_whitespace().collect();
    if words.is_empty() {
        return String::new();
    }

    let dom = ctx.as_str();
    let mut out_parts: Vec<String> = Vec::new();
    let mut i = 0usize;

    while i < words.len() {
        let mut matched = false;
        // Thử cụm dài 3 -> 2 -> 1 từ
        for n in (1..=3).rev() {
            if i + n > words.len() {
                continue;
            }
            let slice_raw = words[i..i + n].join(" ");
            let (lead_punct, core, trail_punct) = split_edge_punct(&slice_raw);
            if core.is_empty() {
                continue;
            }
            let core_lower = core.to_lowercase();
            let candidates = if n == 1 {
                candidate_lemmas(&core_lower)
            } else {
                vec![core_lower.clone()]
            };

            for cand in candidates {
                if let Some(tgt) = lookup_term_offline(conn, &cand, direction, dom) {
                    let clean_tgt = strip_paren_annotation(&tgt).to_string();
                    out_parts.push(format!("{lead_punct}{clean_tgt}{trail_punct}"));
                    i += n;
                    matched = true;
                    break;
                }
            }
            if matched {
                break;
            }
        }

        if !matched {
            out_parts.push(words[i].to_string());
            i += 1;
        }
    }

    out_parts.join(" ")
}

fn lookup_term_offline(conn: &Connection, term_lower: &str, dir: Direction, dom: &str) -> Option<String> {
    // 1. Tìm đúng trong domain_terms theo ngữ cảnh hiện tại
    if let Ok(tgt) = conn.query_row(
        "SELECT target_term FROM domain_terms WHERE direction = ?1 AND source_lower = ?2 AND domain = ?3 LIMIT 1",
        params![dir.as_str(), term_lower, dom],
        |r| r.get::<_, String>(0),
    ) {
        return Some(tgt);
    }

    // 2. Tìm nghĩa đầu tiên trong entries/senses (ưu tiên domain khớp)
    if let Ok(def) = conn.query_row(
        "SELECT s.definition FROM entries e
         JOIN senses s ON s.entry_id = e.id
         WHERE e.direction = ?1 AND e.word_lower = ?2
         ORDER BY CASE WHEN s.domain = ?3 THEN 0 ELSE 1 END, s.sort_order ASC, s.id ASC
         LIMIT 1",
        params![dir.as_str(), term_lower, dom],
        |r| r.get::<_, String>(0),
    ) {
        // Rút gọn định nghĩa về nghĩa ngắn đầu tiên
        let first_seg = def
            .split(&[',', ';', '—'][..])
            .next()
            .unwrap_or(&def)
            .trim();
        let cleaned = strip_leading_tag(first_seg);
        if !cleaned.is_empty() {
            return Some(cleaned.to_string());
        }
    }

    None
}

fn strip_leading_tag(s: &str) -> &str {
    let t = s.trim();
    if t.starts_with('(') {
        if let Some(idx) = t.find(')') {
            return t[idx + 1..].trim();
        }
    }
    t
}

fn strip_paren_annotation(s: &str) -> &str {
    if let Some(idx) = s.find('(') {
        s[..idx].split('/').next().unwrap_or("").trim()
    } else {
        s.split('/').next().unwrap_or(s).trim()
    }
}

fn domain_label_vi(d: &str) -> &'static str {
    match d {
        "tech" => "Kỹ thuật",
        "finance" => "Tài chính",
        "business" => "Công việc",
        "academic" => "Học thuật",
        "casual" => "Đời thường",
        _ => "Phổ thông",
    }
}

fn candidate_lemmas(token_lower: &str) -> Vec<String> {
    let mut out = vec![token_lower.to_string()];
    if token_lower.len() > 4 && token_lower.ends_with("ies") {
        out.push(format!("{}y", &token_lower[..token_lower.len() - 3]));
    }
    if token_lower.len() > 3 && token_lower.ends_with("es") {
        out.push(token_lower[..token_lower.len() - 2].to_string());
    }
    if token_lower.len() > 3 && token_lower.ends_with('s') {
        out.push(token_lower[..token_lower.len() - 1].to_string());
    }
    if token_lower.len() > 4 && token_lower.ends_with("ing") {
        out.push(token_lower[..token_lower.len() - 3].to_string());
        out.push(format!("{}e", &token_lower[..token_lower.len() - 3]));
    }
    if token_lower.len() > 4 && token_lower.ends_with("ed") {
        out.push(token_lower[..token_lower.len() - 2].to_string());
        out.push(token_lower[..token_lower.len() - 1].to_string());
    }
    out
}

fn split_edge_punct(s: &str) -> (&str, &str, &str) {
    let mut start = 0usize;
    let mut end = s.len();
    for (idx, ch) in s.char_indices() {
        if ch.is_alphanumeric() {
            start = idx;
            break;
        }
        start = idx + ch.len_utf8();
    }
    for (idx, ch) in s.char_indices().rev() {
        if ch.is_alphanumeric() {
            end = idx + ch.len_utf8();
            break;
        }
        end = idx;
    }
    if start >= end {
        ("", "", s)
    } else {
        (&s[..start], &s[start..end], &s[end..])
    }
}

fn contains_word_or_phrase(haystack: &str, needle: &str) -> bool {
    if needle.is_empty() {
        return false;
    }
    if let Some(pos) = haystack.find(needle) {
        let before_ok = pos == 0
            || !haystack[..pos]
                .chars()
                .next_back()
                .map(|c| c.is_alphanumeric())
                .unwrap_or(false);
        let after_idx = pos + needle.len();
        let after_ok = after_idx >= haystack.len()
            || !haystack[after_idx..]
                .chars()
                .next()
                .map(|c| c.is_alphanumeric())
                .unwrap_or(false);
        before_ok && after_ok
    } else {
        false
    }
}

fn replace_phrase_case_preserving(haystack: &str, needle: &str, replacement: &str) -> Option<String> {
    let lower_h = haystack.to_lowercase();
    let lower_n = needle.to_lowercase();
    let pos = lower_h.find(&lower_n)?;

    let before_ok = pos == 0
        || !lower_h[..pos]
            .chars()
            .next_back()
            .map(|c| c.is_alphanumeric())
            .unwrap_or(false);
    let after_idx = pos + lower_n.len();
    let after_ok = after_idx >= lower_h.len()
        || !lower_h[after_idx..]
            .chars()
            .next()
            .map(|c| c.is_alphanumeric())
            .unwrap_or(false);
    if !before_ok || !after_ok {
        return None;
    }

    // Chuyển byte offset trên chuỗi lowercase sang đúng byte offset trên chuỗi gốc theo char index
    let char_start = lower_h[..pos].chars().count();
    let char_len = lower_n.chars().count();
    let orig_byte_start = haystack
        .char_indices()
        .nth(char_start)
        .map(|(idx, _)| idx)?;
    let orig_byte_end = haystack
        .char_indices()
        .nth(char_start + char_len)
        .map(|(idx, _)| idx)
        .unwrap_or(haystack.len());

    let orig_slice = &haystack[orig_byte_start..orig_byte_end];
    let first_upper = orig_slice
        .chars()
        .next()
        .map(|c| c.is_uppercase())
        .unwrap_or(false);
    let final_rep = if first_upper {
        let mut rchars = replacement.chars();
        match rchars.next() {
            Some(first) => format!("{}{}", first.to_uppercase(), rchars.as_str()),
            None => String::new(),
        }
    } else {
        replacement.to_string()
    };

    Some(format!(
        "{}{}{}",
        &haystack[..orig_byte_start],
        final_rep,
        &haystack[orig_byte_end..]
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::TermDomainMeaning;

    #[test]
    fn test_context_inference_distinguishes_domains() {
        assert_eq!(
            infer_context("Please deploy the branch to production server", Direction::EnVi, None),
            ContextMode::Tech
        );
        assert_eq!(
            infer_context("The bank raised the interest rate on bonds", Direction::EnVi, None),
            ContextMode::Finance
        );
        assert_eq!(
            infer_context("We sat on the river bank with a cup of coffee", Direction::EnVi, None),
            ContextMode::Casual
        );
    }

    #[test]
    fn test_disambiguation_produces_different_translations_per_context() {
        let terms = vec![SensitiveTerm {
            term: "branch".to_string(),
            start_char: 18,
            end_char: 24,
            active_domain: "tech".to_string(),
            active_meaning: "nhánh (Git / mã nguồn)".to_string(),
            other_meanings: vec![
                TermDomainMeaning {
                    domain: "business".to_string(),
                    meaning: "chi nhánh".to_string(),
                    note: String::new(),
                },
                TermDomainMeaning {
                    domain: "casual".to_string(),
                    meaning: "cành cây".to_string(),
                    note: String::new(),
                },
            ],
        }];

        let raw = "Vui lòng tạo một chi nhánh mới";
        let (tech_out, adj, _) = apply_context_post_processing(
            "Please create a new branch",
            raw,
            Direction::EnVi,
            ContextMode::Tech,
            &terms,
        );
        assert!(tech_out.contains("nhánh"));
        assert!(!tech_out.contains("chi nhánh"));
        assert_eq!(adj.len(), 1);
    }

    #[test]
    fn test_offline_translation_varies_across_contexts() {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            r#"
            CREATE TABLE entries (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                word TEXT, word_lower TEXT, word_ascii TEXT, direction TEXT,
                ipa_uk TEXT, ipa_us TEXT, ipa_vi TEXT, sources TEXT, domains TEXT,
                synonyms TEXT, antonyms TEXT, frequency_rank INTEGER
            );
            CREATE TABLE senses (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                entry_id INTEGER, pos TEXT, domain TEXT, definition TEXT, source TEXT, sort_order INTEGER
            );
            CREATE TABLE domain_terms (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                source_term TEXT, source_lower TEXT, target_term TEXT,
                direction TEXT, domain TEXT, note TEXT
            );
            INSERT INTO domain_terms (source_term, source_lower, target_term, direction, domain, note) VALUES
              ('branch', 'branch', 'nhánh (Git)', 'en_vi', 'tech', ''),
              ('branch', 'branch', 'chi nhánh', 'en_vi', 'business', ''),
              ('branch', 'branch', 'cành cây', 'en_vi', 'casual', ''),
              ('bank', 'bank', 'ngân hàng', 'en_vi', 'finance', ''),
              ('bank', 'bank', 'bờ sông', 'en_vi', 'casual', ''),
              ('issue', 'issue', 'lỗi phần mềm', 'en_vi', 'tech', ''),
              ('issue', 'issue', 'phát hành chứng khoán', 'en_vi', 'finance', ''),
              ('issue', 'issue', 'vấn đề công việc', 'en_vi', 'business', '');
            "#,
        )
        .unwrap();

        let branch_tech = offline_context_translate("Please deploy the branch", Direction::EnVi, ContextMode::Tech, &conn);
        let branch_biz = offline_context_translate("Please deploy the branch", Direction::EnVi, ContextMode::Business, &conn);
        assert_ne!(branch_tech, branch_biz);
        assert!(branch_tech.contains("nhánh"));
        assert!(branch_biz.contains("chi nhánh"));

        let bank_fin = offline_context_translate("He went to the bank", Direction::EnVi, ContextMode::Finance, &conn);
        let bank_cas = offline_context_translate("He went to the bank", Direction::EnVi, ContextMode::Casual, &conn);
        assert_ne!(bank_fin, bank_cas);
        assert!(bank_fin.contains("ngân hàng"));
        assert!(bank_cas.contains("bờ sông"));

        let issue_tech = offline_context_translate("Can you fix this issue?", Direction::EnVi, ContextMode::Tech, &conn);
        let issue_fin = offline_context_translate("Can you fix this issue?", Direction::EnVi, ContextMode::Finance, &conn);
        assert_ne!(issue_tech, issue_fin);
    }
}
