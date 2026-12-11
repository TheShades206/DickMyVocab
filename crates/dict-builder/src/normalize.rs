use unicode_normalization::UnicodeNormalization;

/// Chuẩn hóa chuỗi về Unicode NFC và loại bỏ khoảng trắng dư thừa.
pub fn normalize_nfc(input: &str) -> String {
    input
        .trim()
        .nfc()
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Chuyển chuỗi tiếng Việt có dấu (bao gồm đ/Đ) về dạng không dấu chữ thường để tra cứu nhanh.
pub fn strip_vietnamese_diacritics(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.nfd() {
        match ch {
            'đ' | 'Đ' => out.push('d'),
            // Bỏ dấu kết hợp Unicode
            '\u{0300}'..='\u{036f}' => {}
            _ => {
                for lc in ch.to_lowercase() {
                    out.push(lc);
                }
            }
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Chuẩn hóa nhãn từ loại từ tiếng Anh/viết tắt sang nhãn tiếng Việt thống nhất.
pub fn normalize_pos(raw: &str) -> &'static str {
    let lower = raw.trim().to_lowercase();
    match lower.as_str() {
        "n" | "n." | "noun" | "danh từ" | "danh từ chung" | "danh từ riêng" => "danh từ",
        "v" | "v." | "vt" | "vi" | "verb" | "động từ" | "ngoại động từ" | "nội động từ" => {
            "động từ"
        }
        "adj" | "adj." | "adjective" | "tính từ" => "tính từ",
        "adv" | "adv." | "adverb" | "phó từ" | "trạng từ" => "trạng từ",
        "prep" | "prep." | "preposition" | "giới từ" => "giới từ",
        "conj" | "conj." | "conjunction" | "liên từ" => "liên từ",
        "pron" | "pron." | "pronoun" | "đại từ" => "đại từ",
        "interj" | "intj" | "interjection" | "thán từ" => "thán từ",
        "det" | "determiner" | "hạn định từ" => "hạn định từ",
        "art" | "article" | "mạo từ" => "mạo từ",
        "num" | "numeral" | "số từ" => "số từ",
        "classifier" | "loại từ" => "loại từ",
        "idiom" | "thành ngữ" => "thành ngữ",
        "phrase" | "prep_phrase" | "cụm từ" => "cụm từ",
        "abbr" | "abbreviation" | "viết tắt" => "viết tắt",
        "prefix" | "tiền tố" => "tiền tố",
        "suffix" | "hậu tố" => "hậu tố",
        _ => "khác",
    }
}

/// Suy đoán lĩnh vực ngữ cảnh chuẩn (`tech`, `finance`, `business`, `academic`, `casual`, `medicine`, `law`, `general`)
/// từ nhãn chuyên ngành hoặc tag trong dữ liệu gốc.
pub fn classify_domain_hint(hint: &str) -> &'static str {
    let l = hint.to_lowercase();
    if contains_any(
        &l,
        &[
            "tin học",
            "công nghệ thông tin",
            "cntt",
            "lập trình",
            "máy tính",
            "phần mềm",
            "mạng máy tính",
            "kỹ thuật",
            "cơ khí",
            "điện tử",
            "viễn thông",
            "computing",
            "computer",
            "software",
            "programming",
            "internet",
            "networking",
            "engineering",
            "technology",
            "electronics",
            "databases",
        ],
    ) {
        return "tech";
    }
    if contains_any(
        &l,
        &[
            "tài chính",
            "ngân hàng",
            "chứng khoán",
            "kế toán",
            "kinh tế",
            "tiền tệ",
            "bảo hiểm",
            "thuế",
            "finance",
            "banking",
            "accounting",
            "economics",
            "stock",
            "investment",
            "insurance",
            "taxation",
        ],
    ) {
        return "finance";
    }
    if contains_any(
        &l,
        &[
            "thương mại",
            "kinh doanh",
            "quản trị",
            "hành chính",
            "văn phòng",
            "công sở",
            "marketing",
            "business",
            "commerce",
            "management",
            "corporate",
            "formal",
            "trang trọng",
            "lễ nghi",
        ],
    ) {
        return "business";
    }
    if contains_any(
        &l,
        &[
            "toán học",
            "vật lý",
            "hóa học",
            "sinh học",
            "triết học",
            "ngôn ngữ học",
            "văn học",
            "sử học",
            "địa lý",
            "khoa học",
            "học thuật",
            "y học",
            "giải phẫu",
            "dược học",
            "pháp lý",
            "luật học",
            "mathematics",
            "physics",
            "chemistry",
            "biology",
            "linguistics",
            "philosophy",
            "academic",
            "science",
            "medicine",
            "medical",
            "law",
            "legal",
        ],
    ) {
        return "academic";
    }
    if contains_any(
        &l,
        &[
            "thông tục",
            "từ lóng",
            "tiếng lóng",
            "khẩu ngữ",
            "thân mật",
            "đời thường",
            "slang",
            "colloquial",
            "informal",
            "vulgar",
            "humorous",
            "idiomatic",
        ],
    ) {
        return "casual";
    }
    "general"
}

fn contains_any(haystack: &str, needles: &[&str]) -> bool {
    needles.iter().any(|n| haystack.contains(n))
}

/// Bóc nhãn chuyên ngành dạng `(tin học) ...` hoặc `(kỹ thuật) ...` ở đầu định nghĩa FVDP.
pub fn extract_leading_domain(def: &str) -> (&'static str, String) {
    let trimmed = def.trim();
    if trimmed.starts_with('(') {
        if let Some(close_idx) = trimmed.find(')') {
            if close_idx > 1 && close_idx < 48 {
                let tag = &trimmed[1..close_idx];
                let dom = classify_domain_hint(tag);
                if dom != "general" {
                    return (dom, trimmed.to_string());
                }
            }
        }
    }
    ("general", trimmed.to_string())
}
