use rusqlite::{params, Connection};
use unicode_normalization::UnicodeNormalization;

use crate::models::{Direction, DirectionMode};

/// Chuẩn hóa chuỗi tiếng Việt về không dấu chữ thường (kể cả đ/Đ) để tìm kiếm linh hoạt.
pub fn strip_vietnamese_diacritics(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.nfd() {
        match ch {
            'đ' | 'Đ' => out.push('d'),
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

/// Kiểm tra chuỗi có chứa ký tự tiếng Việt có dấu đặc trưng hay không.
pub fn has_vietnamese_diacritics(input: &str) -> bool {
    input.chars().any(|c| {
        matches!(
            c,
            'ă' | 'Ă' | 'â' | 'Â' | 'đ' | 'Đ' | 'ê' | 'Ê' | 'ô' | 'Ô' | 'ơ' | 'Ơ' | 'ư' | 'Ư'
                | 'á' | 'à' | 'ả' | 'ã' | 'ạ' | 'Á' | 'À' | 'Ả' | 'Ã' | 'Ạ'
                | 'ắ' | 'ằ' | 'ẳ' | 'ẵ' | 'ặ' | 'ấ' | 'ầ' | 'ẩ' | 'ẫ' | 'ậ'
                | 'é' | 'è' | 'ẻ' | 'ẽ' | 'ẹ' | 'ế' | 'ề' | 'ể' | 'ễ' | 'ệ'
                | 'í' | 'ì' | 'ỉ' | 'ĩ' | 'ị' | 'ó' | 'ò' | 'ỏ' | 'õ' | 'ọ'
                | 'ố' | 'ồ' | 'ổ' | 'ỗ' | 'ộ' | 'ớ' | 'ờ' | 'ở' | 'ỡ' | 'ợ'
                | 'ú' | 'ù' | 'ủ' | 'ũ' | 'ụ' | 'ứ' | 'ừ' | 'ử' | 'ữ' | 'ự'
                | 'ý' | 'ỳ' | 'ỷ' | 'ỹ' | 'ỵ'
        )
    })
}

const EN_STOPWORDS: &[&str] = &[
    "the", "is", "are", "was", "were", "have", "has", "had", "will", "would", "can", "could",
    "should", "please", "with", "from", "that", "this", "these", "those", "for", "and", "not",
    "you", "your", "they", "their", "what", "which", "when", "where", "how", "about", "into",
    "branch", "commit", "deploy", "server", "bank", "interest", "issue",
];

const VI_ASCII_WORDS: &[&str] = &[
    "khong", "nhung", "duoc", "nguoi", "chung", "trong", "thanh", "chuyen", "ngan", "hang",
    "xin", "chao", "cam", "on", "vui", "long", "nhanh", "luong", "phat", "trien", "trien",
    "khai", "cong", "viec", "tai", "chinh", "ky", "thuat", "hoc", "thuat", "lam", "gi", "nao",
    "cua", "va", "la", "mot", "nhieu", "rat", "nay", "kia", "cho", "toi", "ban", "anh", "chi",
];

/// Tự động nhận diện chiều dịch cứng Anh <-> Việt (hoặc tôn trọng chế độ người dùng khóa cứng).
pub fn resolve_direction(
    text: &str,
    mode: DirectionMode,
    dict_conn: Option<&Connection>,
) -> Direction {
    match mode {
        DirectionMode::EnVi => return Direction::EnVi,
        DirectionMode::ViEn => return Direction::ViEn,
        DirectionMode::Auto => {}
    }

    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Direction::EnVi;
    }

    // 1. Có dấu tiếng Việt -> chắc chắn Việt -> Anh
    if has_vietnamese_diacritics(trimmed) {
        return Direction::ViEn;
    }

    let lower = trimmed.to_lowercase();
    let tokens: Vec<&str> = lower
        .split(|c: char| !c.is_alphanumeric())
        .filter(|t| !t.is_empty())
        .collect();

    if tokens.is_empty() {
        return Direction::EnVi;
    }

    // 2. So khớp từ điển dấu hiệu tiếng Anh vs tiếng Việt không dấu
    let mut en_score = 0i32;
    let mut vi_score = 0i32;
    for tok in &tokens {
        if EN_STOPWORDS.contains(tok) {
            en_score += 2;
        }
        if VI_ASCII_WORDS.contains(tok) {
            vi_score += 2;
        }
        // Tiếng Anh thường có các tổ hợp chữ cái không tồn tại trong tiếng Việt thuần
        if tok.contains('w') || tok.contains('j') || tok.contains('z') || tok.contains('f') {
            en_score += 1;
        }
    }

    if vi_score > en_score {
        return Direction::ViEn;
    }
    if en_score > vi_score {
        return Direction::EnVi;
    }

    // 3. Nếu là cụm 1-3 từ không dấu mơ hồ (vd "hoa binh", "ngan hang" vs "hello", "branch"), đối chiếu DB
    if let Some(conn) = dict_conn {
        let ascii = strip_vietnamese_diacritics(&lower);
        let en_match: bool = conn
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM entries WHERE direction='en_vi' AND word_lower=?1 LIMIT 1)",
                params![lower],
                |r| r.get(0),
            )
            .unwrap_or(false);
        let vi_match: bool = conn
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM entries WHERE direction='vi_en' AND word_ascii=?1 LIMIT 1)",
                params![ascii],
                |r| r.get(0),
            )
            .unwrap_or(false);

        if vi_match && !en_match {
            return Direction::ViEn;
        }
        if en_match && !vi_match {
            return Direction::EnVi;
        }
    }

    Direction::EnVi
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_strip_diacritics_handles_d_stroke() {
        assert_eq!(strip_vietnamese_diacritics("Ngân hàng Đống Đa"), "ngan hang dong da");
        assert_eq!(strip_vietnamese_diacritics("triển khai nhánh mới"), "trien khai nhanh moi");
    }

    #[test]
    fn test_detect_direction_en_and_vi() {
        assert_eq!(
            resolve_direction("Please deploy the branch", DirectionMode::Auto, None),
            Direction::EnVi
        );
        assert_eq!(
            resolve_direction("Vui lòng triển khai nhánh mới", DirectionMode::Auto, None),
            Direction::ViEn
        );
        assert_eq!(
            resolve_direction("ngan hang", DirectionMode::Auto, None),
            Direction::ViEn
        );
        // Khóa cứng chiều thủ công
        assert_eq!(
            resolve_direction("xin chào", DirectionMode::EnVi, None),
            Direction::EnVi
        );
    }
}
