# DickMyVocab

Ứng dụng từ điển song ngữ **Tiếng Anh ↔ Tiếng Việt** chạy bằng **Rust + Tauri v2**, tích hợp kho dữ liệu đa nguồn quy mô lớn (**376.336+ mục từ**), giao diện **Paper & Ink** dịu mắt, dịch trực tiếp theo ngữ cảnh (không cần AI cục bộ hay API key) và tự động kiểm tra/cập nhật mỗi khi có bản mới trên GitHub Releases.

## Tính năng chính

- **Chỉ hỗ trợ 2 chiều Anh ↔ Việt**: Tự động nhận diện chiều dịch (cả tiếng Việt có dấu lẫn không dấu) hoặc khóa cứng chiều thủ công (`Tab`).
- **Kho từ điển offline siêu lớn (376.336+ mục từ)**: Hợp nhất từ FVDP Hồ Ngọc Đức (`anhviet109K` & `vietanh`), English Wiktionary (`vi2en`), ScienceGlossary, Wikipedia Bilingual Lexicon và ContextLexicon, lập chỉ mục SQLite FTS5 + sửa lỗi chính tả `Jaro-Winkler`.
- **Nút gạt Online / Offline hoàn toàn**: Bật Offline ngay trên thanh bên hoặc trong Cài đặt để ngắt toàn bộ kết nối mạng và sử dụng 100% dữ liệu cục bộ.
- **Dịch trực tiếp theo ngữ cảnh (0 AI local, 0 API key)**: Hỗ trợ 6 chế độ (`Tự động`, `Đời thường`, `Công việc`, `Kỹ thuật / IT`, `Học thuật`, `Tài chính`), tự phát hiện từ đa nghĩa nhạy ngữ cảnh, đối chiếu đa ngữ cảnh và tự động chuyển sang dịch offline khi mất mạng hoặc bật chế độ Offline.
- **Tùy biến hiển thị linh hoạt**: Chỉnh tỷ lệ Scale ứng dụng (`85%` – `130%`), 4 mức cỡ chữ (`Nhỏ`, `Vừa`, `Lớn`, `Rất lớn`), thanh bên đóng/mở nhanh khi di chuột vào biểu tượng `D`, trang Cài đặt tự động chia 2 cột khi mở rộng cửa sổ (tự thu về 1 cột khi Scale > 100%).
- **Changelog & Tự động cập nhật**: Hiển thị popup nhật ký thay đổi mỗi lần mở ứng dụng hoặc khi lên phiên bản mới, tự động kiểm tra và tải bản mới từ GitHub Releases (`TheShades206/DickMyVocab`).
- **Phím tắt nhanh**:
  - `Ctrl+Shift+D`: Mở cửa sổ **Tra nhanh** ở bất kỳ ứng dụng nào (tự đọc clipboard).
  - `Ctrl+K`: Tập trung vào ô tìm kiếm từ điển.
  - `Tab`: Đổi chiều Anh ↔ Việt.
  - `Ctrl+=` / `Ctrl+-` / `Ctrl+0`: Tăng / giảm / đặt lại Scale giao diện.
  - `Alt+1 .. 4`: Chuyển nhanh giữa Từ điển, Dịch ngữ cảnh, Sổ từ vựng và Cài đặt.

## Cài đặt & Sử dụng

Tải phiên bản mới nhất tại mục [Releases](https://github.com/TheShades206/DickMyVocab/releases):
- **Bản cài đặt Windows**: `DickMyVocab_<version>_x64-setup.exe` (khuyên dùng, hỗ trợ tự cập nhật trực tiếp).
- **Bản chạy ngay (Portable)**: giải nén `DickMyVocab_<version>_x64-portable.zip` và mở `DickMyVocab.exe`.

## Quy trình phát hành bản cập nhật mới

Mỗi khi phát hành phiên bản mới (ví dụ `0.3.0`):
1. Cập nhật nội dung thay đổi mới vào đầu mảng `CHANGELOG_RELEASES` và nâng `APP_VERSION` trong `src/data/changelog.ts`.
2. Đồng bộ `version` trong `package.json`, `src-tauri/Cargo.toml` và `src-tauri/tauri.conf.json`.
3. Chạy kiểm thử & đóng gói `scripts/build-release.ps1` rồi commit, tạo tag `v0.3.0` và đẩy lên GitHub (GitHub Actions hoặc script thủ công sẽ tạo Release kèm file `.exe` & `.zip` để người dùng nhận Changelog và tự động cập nhật).
