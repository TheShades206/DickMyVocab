export interface ChangelogEntry {
  version: string;
  date: string;
  title: string;
  highlights: string[];
}

export const APP_VERSION = "0.3.1";

export const CHANGELOG_RELEASES: ChangelogEntry[] = [
  {
    version: "0.3.1",
    date: "2026-12-12",
    title: "Bản vá hiệu năng: Tìm kiếm tức thì, không còn giật lag khi gõ từ",
    highlights: [
      "Tối ưu truy vấn SQLite từ quét toàn bảng sang B-tree index range scan (loại bỏ toán tử OR và LIKE gây chậm trên 376.336+ mục từ) và tách truy vấn nghĩa xem trước.",
      "Chuyển các lệnh tra từ và tải chi tiết mục từ sang luồng bất đồng bộ (spawn_blocking) để không bao giờ chặn giao diện khi gõ nhanh.",
      "Tối ưu React.memo, debounce tìm kiếm và chống xử lý kết quả cũ đến trễ giúp gõ từ mượt mà tức thì.",
    ],
  },
  {
    version: "0.3.0",
    date: "2026-12-11",
    title: "Biểu tượng Sáng/Tối mới & Giao diện toàn khung không thanh trượt ngang",
    highlights: [
      "Cập nhật bộ biểu tượng ứng dụng DickMyVocab thiết kế riêng cho cả chế độ Nền sáng và Nền tối (tự động đổi cả biểu tượng thanh bên lẫn biểu tượng cửa sổ Windows khi chuyển theme).",
      "Giãn rộng toàn bộ các màn hình Từ điển, Dịch ngữ cảnh, Sổ từ vựng và Cài đặt để lấp kín không gian hai bên trên màn hình lớn.",
      "Tối ưu responsive toàn diện khi người dùng phóng to Scale (lên tới 130%) để bố cục tự xuống dòng gọn gàng và loại bỏ hoàn toàn thanh trượt ngang.",
    ],
  },
  {
    version: "0.2.0",
    date: "2026-12-11",
    title: "Chế độ Offline hoàn toàn, Tùy biến Scale & Thanh bên thông minh",
    highlights: [
      "Thêm nút gạt Online / Offline hoàn toàn ở thanh bên và Cài đặt: khi bật Offline, mọi kết nối mạng (dịch trực tuyến, làm giàu từ điển, tải audio ngoài, kiểm tra cập nhật) đều được ngắt tuyệt đối để chạy 100% bằng kho dữ liệu cục bộ.",
      "Thêm thanh chỉnh tỷ lệ hiển thị ứng dụng (Scale 85% – 130%, phím tắt Ctrl+= / Ctrl+- / Ctrl+0) và 4 mức cỡ chữ (Nhỏ, Vừa, Lớn, Rất lớn).",
      "Giao diện Cài đặt tự động chia 2 cột cân đối khi mở rộng cửa sổ, và tự thu về 1 cột nếu bạn đang phóng to Scale trên 100%.",
      "Nâng cấp thanh bên: di chuột vào biểu tượng chữ D sẽ chuyển thành nút mở thanh bên, và khi đã mở sẽ chuyển thành nút đóng thanh bên.",
      "Thêm cửa sổ Nhật ký thay đổi (Changelog) hiển thị mỗi khi mở ứng dụng và cập nhật mỗi phiên bản mới.",
    ],
  },
  {
    version: "0.1.0",
    date: "2026-12-11",
    title: "Phát hành đầu tiên — Từ điển Anh ↔ Việt Paper & Ink",
    highlights: [
      "Tổng hợp kho từ điển offline 376.336+ mục từ Anh ↔ Việt, 527.019 nghĩa và 61.138 ví dụ song ngữ từ FVDP Hồ Ngọc Đức, Wiktionary, ScienceGlossary, Wikipedia Bilingual và ContextLexicon.",
      "Dịch trực tiếp theo 6 ngữ cảnh (Tự động, Đời thường, Công việc, Kỹ thuật / IT, Học thuật, Tài chính) hoàn toàn không dùng AI cục bộ hay API key.",
      "Hỗ trợ tra nhanh toàn hệ thống bằng Ctrl+Shift+D, Sổ tay từ vựng (xuất CSV/JSON) và tự động kiểm tra bản mới qua GitHub Releases.",
    ],
  },
];
