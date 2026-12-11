# DickMyVocab

Ứng dụng từ điển song ngữ **Tiếng Anh ↔ Tiếng Việt** chạy bằng **Rust + Tauri v2**, tích hợp kho dữ liệu đa nguồn quy mô lớn (**376.000+ mục từ**), giao diện **Paper & Ink** dịu mắt, dịch trực tiếp theo ngữ cảnh (không cần AI cục bộ hay API key) và tự động kiểm tra/cập nhật mỗi khi có bản mới trên GitHub Releases.

## Tính năng chính

- **Chỉ hỗ trợ 2 chiều Anh ↔ Việt**: Tự động nhận diện chiều dịch (cả tiếng Việt có dấu lẫn không dấu) hoặc khóa cứng chiều thủ công (`Tab`).
- **Kho từ điển offline siêu lớn (376.336+ mục từ)**: Hợp nhất từ FVDP Hồ Ngọc Đức (`anhviet109K` & `vietanh`), English Wiktionary (`vi2en`), ScienceGlossary, Wikipedia Bilingual Lexicon và ContextLexicon, lập chỉ mục SQLite FTS5 + sửa lỗi chính tả `Jaro-Winkler`.
- **Dịch trực tiếp theo ngữ cảnh (0 AI local, 0 API key)**: Hỗ trợ 6 chế độ (`Tự động`, `Đời thường`, `Công việc`, `Kỹ thuật / IT`, `Học thuật`, `Tài chính`), tự phát hiện từ đa nghĩa nhạy ngữ cảnh, đối chiếu đa ngữ cảnh và tự động chuyển sang chế độ dịch offline khi mất mạng.
- **Tự động cập nhật**: Tự kiểm tra bản phát hành mới từ GitHub Releases (`TheShades206/DickMyVocab`) khi khởi động hoặc kiểm tra thủ công trong mục **Cài đặt**, tải streaming và mở bộ cài đặt chỉ với một lần bấm.
- **Phím tắt nhanh**:
  - `Ctrl+Shift+D`: Mở cửa sổ **Tra nhanh** ở bất kỳ ứng dụng nào (tự đọc clipboard).
  - `Ctrl+K`: Tập trung vào ô tìm kiếm từ điển.
  - `Tab`: Đổi chiều Anh ↔ Việt.
  - `Alt+1 .. 4`: Chuyển nhanh giữa Từ điển, Dịch ngữ cảnh, Sổ từ vựng và Cài đặt.

## Cài đặt & Sử dụng

Tải phiên bản mới nhất tại mục [Releases](https://github.com/TheShades206/DickMyVocab/releases):
- **Bản cài đặt Windows**: `DickMyVocab_<version>_x64-setup.exe` (khuyên dùng, hỗ trợ tự cập nhật trực tiếp).
- **Bản chạy ngay (Portable)**: giải nén `DickMyVocab_<version>_x64-portable.zip` và mở `DickMyVocab.exe`.

## Tự biên dịch từ mã nguồn

Yêu cầu: Rust (`cargo`), Node.js (`npm`), Visual Studio Build Tools (MSVC) và WebView2 Runtime trên Windows.

```powershell
npm install
powershell -ExecutionPolicy Bypass -File scripts/build-dict.ps1 -Profile full
powershell -ExecutionPolicy Bypass -File scripts/build-release.ps1
```

Để phát hành phiên bản mới tự động lên GitHub Releases (GitHub Actions):
```powershell
# Cập nhật version trong package.json và src-tauri/tauri.conf.json + src-tauri/Cargo.toml
git add -A
git commit -m "chore: release v0.2.0"
git tag v0.2.0
git push origin main --tags
```
