use anyhow::Result;

use crate::storage::DictWriter;

struct CuratedPair {
    en: &'static str,
    vi: &'static str,
    domain: &'static str,
    note: &'static str,
}

const CURATED_PAIRS: &[CuratedPair] = &[
    // --- BANK ---
    CuratedPair { en: "bank", vi: "ngân hàng", domain: "finance", note: "Tổ chức tài chính giữ và cho vay tiền" },
    CuratedPair { en: "bank", vi: "ngân hàng", domain: "business", note: "Giao dịch ngân hàng doanh nghiệp" },
    CuratedPair { en: "bank", vi: "bờ sông", domain: "casual", note: "Dải đất dọc theo bờ sông, hồ" },
    CuratedPair { en: "bank", vi: "ngân hàng dữ liệu / thanh ghi", domain: "tech", note: "Nhóm thanh ghi hoặc khối bộ nhớ" },
    // --- BRANCH ---
    CuratedPair { en: "branch", vi: "nhánh (Git / mã nguồn)", domain: "tech", note: "Nhánh phát triển độc lập trong hệ thống quản lý phiên bản" },
    CuratedPair { en: "branch", vi: "chi nhánh", domain: "business", note: "Văn phòng hoặc điểm giao dịch trực thuộc công ty" },
    CuratedPair { en: "branch", vi: "chi nhánh ngân hàng", domain: "finance", note: "Điểm giao dịch tài chính của ngân hàng" },
    CuratedPair { en: "branch", vi: "cành cây", domain: "casual", note: "Nhánh mọc ra từ thân cây" },
    CuratedPair { en: "branch", vi: "phân nhánh", domain: "academic", note: "Chuyên ngành hoặc nhánh nghiên cứu" },
    // --- COMMIT ---
    CuratedPair { en: "commit", vi: "ghi nhận thay đổi (commit)", domain: "tech", note: "Lưu bản chụp thay đổi mã nguồn vào kho Git" },
    CuratedPair { en: "commit", vi: "cam kết", domain: "business", note: "Hứa hẹn thực hiện nghĩa vụ công việc" },
    CuratedPair { en: "commit", vi: "cam kết giải ngân", domain: "finance", note: "Cam kết cấp vốn hoặc tín dụng" },
    CuratedPair { en: "commit", vi: "phạm phải / gắn bó", domain: "casual", note: "Thực hiện hành động hoặc toàn tâm gắn bó" },
    // --- THREAD ---
    CuratedPair { en: "thread", vi: "luồng thực thi (thread)", domain: "tech", note: "Đơn vị xử lý song song trong tiến trình CPU" },
    CuratedPair { en: "thread", vi: "chuỗi bình luận", domain: "casual", note: "Sợi chỉ hoặc chuỗi tin nhắn liên tiếp" },
    CuratedPair { en: "thread", vi: "luồng trao đổi", domain: "business", note: "Chuỗi email hoặc thảo luận theo chủ đề" },
    // --- RUN ---
    CuratedPair { en: "run", vi: "chạy / thực thi", domain: "tech", note: "Khởi chạy chương trình, script hoặc bộ kiểm thử" },
    CuratedPair { en: "run", vi: "vận hành / điều hành", domain: "business", note: "Quản lý hoạt động doanh nghiệp hoặc dự án" },
    CuratedPair { en: "run", vi: "đợt rút tiền ồ ạt", domain: "finance", note: "Bank run — rút tiền hàng loạt khỏi ngân hàng" },
    CuratedPair { en: "run", vi: "chạy bộ / chạy", domain: "casual", note: "Di chuyển nhanh bằng chân" },
    CuratedPair { en: "run", vi: "lần chạy thử nghiệm", domain: "academic", note: "Một lượt thí nghiệm hoặc mô phỏng" },
    // --- BUILD ---
    CuratedPair { en: "build", vi: "biên dịch / bản dựng (build)", domain: "tech", note: "Biên dịch mã nguồn thành phần mềm chạy được" },
    CuratedPair { en: "build", vi: "xây dựng", domain: "casual", note: "Dựng nên công trình hoặc thói quen" },
    CuratedPair { en: "build", vi: "xây dựng quan hệ / năng lực", domain: "business", note: "Phát triển đối tác hoặc quy trình" },
    // --- DEPLOY ---
    CuratedPair { en: "deploy", vi: "triển khai lên hệ thống", domain: "tech", note: "Đưa phần mềm/dịch vụ lên máy chủ vận hành" },
    CuratedPair { en: "deploy", vi: "phân bổ / điều động", domain: "business", note: "Sắp xếp nhân sự hoặc nguồn lực" },
    CuratedPair { en: "deploy", vi: "giải ngân / phân bổ vốn", domain: "finance", note: "Đưa nguồn vốn vào đầu tư" },
    // --- SERVER / HOST / PORT ---
    CuratedPair { en: "server", vi: "máy chủ", domain: "tech", note: "Hệ thống cung cấp dịch vụ và dữ liệu qua mạng" },
    CuratedPair { en: "server", vi: "nhân viên phục vụ", domain: "casual", note: "Người phục vụ bàn ở nhà hàng" },
    CuratedPair { en: "host", vi: "máy chủ lưu trữ (host)", domain: "tech", note: "Thiết bị hoặc dịch vụ chạy ứng dụng" },
    CuratedPair { en: "host", vi: "chủ nhà / người dẫn chương trình", domain: "casual", note: "Người đón tiếp khách hoặc dẫn sự kiện" },
    CuratedPair { en: "host", vi: "chủ trì", domain: "business", note: "Đơn vị đứng ra tổ chức hội nghị/cuộc họp" },
    CuratedPair { en: "port", vi: "cổng kết nối (port)", domain: "tech", note: "Cổng mạng TCP/UDP hoặc cổng phần cứng" },
    CuratedPair { en: "port", vi: "cảng biển", domain: "business", note: "Cảng bốc dỡ hàng hóa xuất nhập khẩu" },
    // --- STATE / CLASS / OBJECT ---
    CuratedPair { en: "state", vi: "trạng thái (state)", domain: "tech", note: "Dữ liệu trạng thái hiện tại của ứng dụng" },
    CuratedPair { en: "state", vi: "bang / quốc gia", domain: "academic", note: "Đơn vị hành chính hoặc nhà nước" },
    CuratedPair { en: "state", vi: "nêu rõ / phát biểu", domain: "business", note: "Trình bày chính thức trong văn bản" },
    CuratedPair { en: "class", vi: "lớp (class)", domain: "tech", note: "Khuôn mẫu đối tượng trong lập trình hướng đối tượng" },
    CuratedPair { en: "class", vi: "lớp học", domain: "casual", note: "Buổi học hoặc nhóm học sinh" },
    CuratedPair { en: "class", vi: "tầng lớp / hạng", domain: "academic", note: "Phân tầng xã hội hoặc phân loại khoa học" },
    CuratedPair { en: "object", vi: "đối tượng (object)", domain: "tech", note: "Thực thể dữ liệu có thuộc tính và phương thức" },
    CuratedPair { en: "object", vi: "vật thể / đồ vật", domain: "casual", note: "Đồ vật cụ thể có thể nhìn thấy, chạm vào" },
    CuratedPair { en: "object", vi: "phản đối", domain: "business", note: "Bày tỏ sự không đồng ý trong cuộc họp" },
    // --- ISSUE / PULL / MERGE / PATCH / BUG ---
    CuratedPair { en: "issue", vi: "lỗi / phiếu công việc (issue)", domain: "tech", note: "Yêu cầu sửa lỗi hoặc tính năng trên kho mã" },
    CuratedPair { en: "issue", vi: "vấn đề cần xử lý", domain: "business", note: "Trở ngại hoặc đầu mục cần giải quyết" },
    CuratedPair { en: "issue", vi: "phát hành (cổ phiếu / trái phiếu)", domain: "finance", note: "Đưa chứng khoán hoặc hóa đơn ra lưu hành" },
    CuratedPair { en: "issue", vi: "số báo / ấn phẩm", domain: "academic", note: "Số xuất bản của tạp chí khoa học" },
    CuratedPair { en: "bug", vi: "lỗi phần mềm (bug)", domain: "tech", note: "Sai sót trong mã nguồn gây hành vi sai" },
    CuratedPair { en: "bug", vi: "con bọ / côn trùng", domain: "casual", note: "Côn trùng nhỏ" },
    CuratedPair { en: "patch", vi: "bản vá lỗi (patch)", domain: "tech", note: "Gói cập nhật sửa lỗi hoặc lỗ hổng bảo mật" },
    CuratedPair { en: "patch", vi: "miếng vá", domain: "casual", note: "Miếng vải hoặc miếng dán che vết rách" },
    CuratedPair { en: "merge", vi: "hợp nhất nhánh (merge)", domain: "tech", note: "Gộp thay đổi từ nhánh này sang nhánh khác" },
    CuratedPair { en: "merge", vi: "sáp nhập doanh nghiệp", domain: "finance", note: "M&A — hợp nhất hai công ty thành một" },
    CuratedPair { en: "pull", vi: "kéo mã nguồn về (pull)", domain: "tech", note: "Tải và gộp thay đổi mới nhất từ kho từ xa" },
    CuratedPair { en: "pull", vi: "kéo", domain: "casual", note: "Dùng lực kéo vật lại gần" },
    // --- CACHE / POOL / TABLE / FIELD / KEY / INDEX ---
    CuratedPair { en: "cache", vi: "bộ nhớ đệm (cache)", domain: "tech", note: "Vùng lưu tạm giúp truy xuất dữ liệu siêu nhanh" },
    CuratedPair { en: "pool", vi: "nhóm tài nguyên dùng chung (pool)", domain: "tech", note: "Connection pool / Thread pool tái sử dụng tài nguyên" },
    CuratedPair { en: "pool", vi: "quỹ vốn góp chung", domain: "finance", note: "Quỹ tập hợp vốn từ nhiều nhà đầu tư" },
    CuratedPair { en: "pool", vi: "hồ bơi", domain: "casual", note: "Bể bơi hoặc vũng nước" },
    CuratedPair { en: "table", vi: "bảng dữ liệu (table)", domain: "tech", note: "Cấu trúc hàng và cột trong cơ sở dữ liệu" },
    CuratedPair { en: "table", vi: "cái bàn", domain: "casual", note: "Đồ nội thất có mặt phẳng và chân" },
    CuratedPair { en: "table", vi: "bảng số liệu", domain: "academic", note: "Bảng tổng hợp dữ liệu nghiên cứu" },
    CuratedPair { en: "field", vi: "trường dữ liệu (field)", domain: "tech", note: "Thuộc tính hoặc cột trong bản ghi/biểu mẫu" },
    CuratedPair { en: "field", vi: "lĩnh vực nghiên cứu", domain: "academic", note: "Chuyên ngành khoa học" },
    CuratedPair { en: "field", vi: "cánh đồng / sân bóng", domain: "casual", note: "Khoảng đất rộng trồng trọt hoặc chơi thể thao" },
    CuratedPair { en: "key", vi: "khóa (key)", domain: "tech", note: "Khóa chính, khóa ngoại hoặc API key bảo mật" },
    CuratedPair { en: "key", vi: "chìa khóa / phím bấm", domain: "casual", note: "Chìa mở khóa hoặc phím trên bàn phím" },
    CuratedPair { en: "key", vi: "then chốt / trọng yếu", domain: "business", note: "Yếu tố quyết định thành công" },
    CuratedPair { en: "index", vi: "chỉ mục (index)", domain: "tech", note: "Cấu trúc tăng tốc độ tìm kiếm trong database" },
    CuratedPair { en: "index", vi: "chỉ số thị trường", domain: "finance", note: "Chỉ số chứng khoán hoặc chỉ số giá" },
    CuratedPair { en: "index", vi: "mục lục / bảng tra cứu", domain: "academic", note: "Bảng chỉ dẫn cuối sách" },
    // --- INTEREST / BOND / SHARE / STOCK / MARGIN / RETURN / YIELD / CAPITAL / BALANCE ---
    CuratedPair { en: "interest", vi: "lãi suất / tiền lãi", domain: "finance", note: "Chi phí vay vốn hoặc lợi tức từ tiền gửi" },
    CuratedPair { en: "interest", vi: "quyền lợi / cổ phần lợi ích", domain: "business", note: "Lợi ích liên quan của các bên" },
    CuratedPair { en: "interest", vi: "sở thích / sự quan tâm", domain: "casual", note: "Điều khiến bạn thấy hứng thú" },
    CuratedPair { en: "bond", vi: "trái phiếu", domain: "finance", note: "Chứng khoán nợ do chính phủ hoặc doanh nghiệp phát hành" },
    CuratedPair { en: "bond", vi: "liên kết hóa học", domain: "academic", note: "Liên kết giữa các nguyên tử" },
    CuratedPair { en: "bond", vi: "sự gắn kết", domain: "casual", note: "Tình cảm gắn bó giữa người với người" },
    CuratedPair { en: "share", vi: "cổ phần / cổ phiếu", domain: "finance", note: "Đơn vị sở hữu vốn trong công ty cổ phần" },
    CuratedPair { en: "share", vi: "chia sẻ", domain: "casual", note: "Dùng chung hoặc gửi cho người khác" },
    CuratedPair { en: "share", vi: "thị phần", domain: "business", note: "Tỷ trọng doanh số trên thị trường" },
    CuratedPair { en: "stock", vi: "chứng khoán / cổ phiếu", domain: "finance", note: "Cổ phiếu niêm yết trên sàn giao dịch" },
    CuratedPair { en: "stock", vi: "hàng tồn kho", domain: "business", note: "Lượng hàng hóa sẵn có trong kho" },
    CuratedPair { en: "stock", vi: "nước dùng (nấu ăn)", domain: "casual", note: "Nước hầm xương hoặc rau củ" },
    CuratedPair { en: "margin", vi: "biên lợi nhuận / ký quỹ (margin)", domain: "finance", note: "Chênh lệch lợi nhuận hoặc giao dịch ký quỹ" },
    CuratedPair { en: "margin", vi: "lề trang / khoảng trống", domain: "tech", note: "Khoảng cách lề CSS hoặc lề trang in" },
    CuratedPair { en: "margin", vi: "lề giấy", domain: "casual", note: "Phần mép trống quanh trang vở" },
    CuratedPair { en: "return", vi: "tỷ suất sinh lời", domain: "finance", note: "ROI — lợi nhuận thu về trên vốn đầu tư" },
    CuratedPair { en: "return", vi: "trả về giá trị (return)", domain: "tech", note: "Kết quả hàm trả về cho nơi gọi" },
    CuratedPair { en: "return", vi: "trả lại / quay về", domain: "casual", note: "Trở lại nơi cũ hoặc hoàn trả đồ" },
    CuratedPair { en: "yield", vi: "lợi suất", domain: "finance", note: "Thu nhập định kỳ trên trái phiếu hoặc cổ phiếu" },
    CuratedPair { en: "yield", vi: "tạo ra giá trị (yield)", domain: "tech", note: "Từ khóa tạm dừng generator và trả ra phần tử" },
    CuratedPair { en: "yield", vi: "sản lượng / nhường đường", domain: "casual", note: "Thu hoạch hoặc nhường quyền ưu tiên" },
    CuratedPair { en: "capital", vi: "nguồn vốn", domain: "finance", note: "Tiền và tài sản đưa vào kinh doanh/đầu tư" },
    CuratedPair { en: "capital", vi: "thủ đô / chữ hoa", domain: "casual", note: "Thành phố trung tâm quốc gia hoặc chữ viết hoa" },
    CuratedPair { en: "balance", vi: "số dư tài khoản / bảng cân đối", domain: "finance", note: "Tiền còn lại trong tài khoản hoặc cân đối kế toán" },
    CuratedPair { en: "balance", vi: "cân bằng tải (load balance)", domain: "tech", note: "Phân phối đều lưu lượng giữa các máy chủ" },
    CuratedPair { en: "balance", vi: "sự thăng bằng", domain: "casual", note: "Trạng thái giữ vững không nghiêng ngả" },
    // --- ASSET / LIABILITY / CREDIT / DEBIT / DRAFT / CHECK / BILL / NOTE ---
    CuratedPair { en: "asset", vi: "tài sản tài chính", domain: "finance", note: "Nguồn lực có giá trị kinh tế sở hữu" },
    CuratedPair { en: "asset", vi: "tài nguyên tĩnh (ảnh, font, CSS)", domain: "tech", note: "Tệp tài nguyên đi kèm trong ứng dụng" },
    CuratedPair { en: "liability", vi: "nợ phải trả", domain: "finance", note: "Nghĩa vụ tài chính của doanh nghiệp" },
    CuratedPair { en: "liability", vi: "trách nhiệm pháp lý", domain: "business", note: "Nghĩa vụ chịu trách nhiệm trước hợp đồng/pháp luật" },
    CuratedPair { en: "credit", vi: "tín dụng / ghi có", domain: "finance", note: "Hạn mức vay hoặc bút toán tăng số dư" },
    CuratedPair { en: "credit", vi: "tín chỉ học phần", domain: "academic", note: "Đơn vị đo khối lượng học tập đại học" },
    CuratedPair { en: "credit", vi: "ghi nhận công lao", domain: "casual", note: "Lời khen hoặc nhắc tên tác giả" },
    CuratedPair { en: "draft", vi: "hối phiếu / lệnh chi", domain: "finance", note: "Chứng từ yêu cầu thanh toán" },
    CuratedPair { en: "draft", vi: "bản nháp / dự thảo", domain: "business", note: "Tài liệu soạn thảo chờ duyệt" },
    CuratedPair { en: "draft", vi: "gió lùa", domain: "casual", note: "Luồng gió thổi qua khe cửa" },
    CuratedPair { en: "check", vi: "tấm séc (chi phiếu)", domain: "finance", note: "Chứng từ thanh toán qua ngân hàng" },
    CuratedPair { en: "check", vi: "kiểm tra điều kiện (check)", domain: "tech", note: "Xác thực dữ liệu hoặc health check" },
    CuratedPair { en: "check", vi: "hóa đơn tính tiền", domain: "casual", note: "Phiếu thanh toán ở quán ăn" },
    CuratedPair { en: "bill", vi: "hóa đơn / kỳ phiếu", domain: "finance", note: "Chứng từ thanh toán hoặc tín phiếu kho bạc" },
    CuratedPair { en: "bill", vi: "dự luật", domain: "academic", note: "Văn bản luật đang chờ thông qua" },
    CuratedPair { en: "bill", vi: "hóa đơn", domain: "casual", note: "Giấy báo tiền điện nước, ăn uống" },
    CuratedPair { en: "note", vi: "kỳ phiếu / trái phiếu ngắn hạn", domain: "finance", note: "Công cụ nợ có kỳ hạn ngắn/trung bình" },
    CuratedPair { en: "note", vi: "ghi chú", domain: "casual", note: "Lời nhắc ngắn" },
    CuratedPair { en: "note", vi: "chú thích học thuật", domain: "academic", note: "Ghi chú cuối trang hoặc phụ lục" },
    // --- PAPER / FIGURE / SCALE / MODEL / SAMPLE / BIAS / DEGREE / TERM / CELL ---
    CuratedPair { en: "paper", vi: "bài báo khoa học", domain: "academic", note: "Công trình nghiên cứu công bố trên tạp chí" },
    CuratedPair { en: "paper", vi: "thương phiếu (commercial paper)", domain: "finance", note: "Chứng từ nợ ngắn hạn" },
    CuratedPair { en: "paper", vi: "tờ giấy", domain: "casual", note: "Chất liệu để viết, in ấn" },
    CuratedPair { en: "figure", vi: "hình minh họa / biểu đồ số liệu", domain: "academic", note: "Hình vẽ hoặc số liệu thống kê trong báo cáo" },
    CuratedPair { en: "figure", vi: "con số tài chính", domain: "finance", note: "Số liệu doanh thu, chi phí" },
    CuratedPair { en: "figure", vi: "vóc dáng / nhân vật", domain: "casual", note: "Hình thể hoặc người nổi tiếng" },
    CuratedPair { en: "scale", vi: "mở rộng khả năng chịu tải (scale)", domain: "tech", note: "Tăng giảm tài nguyên hệ thống theo lưu lượng" },
    CuratedPair { en: "scale", vi: "thang đo / tỷ lệ", domain: "academic", note: "Thước đo mức độ trong khảo sát" },
    CuratedPair { en: "scale", vi: "quy mô kinh doanh", domain: "business", note: "Độ lớn của doanh nghiệp hoặc thị trường" },
    CuratedPair { en: "scale", vi: "cái cân / vảy cá", domain: "casual", note: "Dụng cụ đo trọng lượng hoặc lớp vảy" },
    CuratedPair { en: "model", vi: "mô hình dữ liệu / thuật toán", domain: "tech", note: "Cấu trúc biểu diễn dữ liệu hoặc mô hình học máy" },
    CuratedPair { en: "model", vi: "mô hình lý thuyết", domain: "academic", note: "Khung phân tích khoa học" },
    CuratedPair { en: "model", vi: "mô hình kinh doanh", domain: "business", note: "Cách thức công ty tạo doanh thu" },
    CuratedPair { en: "model", vi: "người mẫu / mẫu sản phẩm", domain: "casual", note: "Người trình diễn hoặc đời sản phẩm" },
    CuratedPair { en: "sample", vi: "mẫu nghiên cứu / mẫu thống kê", domain: "academic", note: "Tập dữ liệu đại diện được lấy mẫu" },
    CuratedPair { en: "sample", vi: "hàng mẫu dùng thử", domain: "business", note: "Sản phẩm mẫu gửi khách hàng" },
    CuratedPair { en: "bias", vi: "thiên lệch thống kê (bias)", domain: "academic", note: "Sai số hệ thống trong thu thập hoặc phân tích mẫu" },
    CuratedPair { en: "bias", vi: "hệ số điều chỉnh (bias)", domain: "tech", note: "Tham số độ lệch trong mạng nơ-ron" },
    CuratedPair { en: "bias", vi: "thiên vị", domain: "casual", note: "Nghiêng về một phía thiếu công bằng" },
    CuratedPair { en: "degree", vi: "bằng cấp học thuật", domain: "academic", note: "Cử nhân, thạc sĩ, tiến sĩ" },
    CuratedPair { en: "degree", vi: "độ (nhiệt độ / góc)", domain: "casual", note: "Đơn vị đo góc hoặc nhiệt độ" },
    CuratedPair { en: "term", vi: "thuật ngữ chuyên ngành", domain: "academic", note: "Từ ngữ có nghĩa xác định trong khoa học" },
    CuratedPair { en: "term", vi: "kỳ hạn / điều khoản", domain: "finance", note: "Thời hạn vay hoặc điều kiện hợp đồng" },
    CuratedPair { en: "term", vi: "học kỳ", domain: "casual", note: "Khoảng thời gian trong năm học" },
    CuratedPair { en: "cell", vi: "tế bào", domain: "academic", note: "Đơn vị cơ bản của sinh vật" },
    CuratedPair { en: "cell", vi: "ô bảng tính / ô nhớ", domain: "tech", note: "Một ô trong bảng dữ liệu hoặc bộ nhớ" },
    CuratedPair { en: "cell", vi: "phòng giam / pin", domain: "casual", note: "Pin tiểu hoặc buồng giam" },
    // --- BUSINESS / OFFICE / STARTUP ---
    CuratedPair { en: "pitch", vi: "bài thuyết trình gọi vốn / chào hàng", domain: "business", note: "Trình bày ý tưởng với nhà đầu tư hoặc khách hàng" },
    CuratedPair { en: "pitch", vi: "cao độ âm thanh / sân bóng", domain: "casual", note: "Độ cao nốt nhạc hoặc mặt sân cỏ" },
    CuratedPair { en: "lead", vi: "khách hàng tiềm năng (lead)", domain: "business", note: "Người hoặc tổ chức có khả năng mua hàng" },
    CuratedPair { en: "lead", vi: "trưởng nhóm kỹ thuật (tech lead)", domain: "tech", note: "Người dẫn dắt định hướng kỹ thuật" },
    CuratedPair { en: "lead", vi: "chì (kim loại) / dẫn đầu", domain: "casual", note: "Kim loại nặng hoặc đi trước" },
    CuratedPair { en: "pipeline", vi: "quy trình tự động CI/CD (pipeline)", domain: "tech", note: "Chuỗi bước build, test, deploy tự động" },
    CuratedPair { en: "pipeline", vi: "danh sách cơ hội bán hàng (sales pipeline)", domain: "business", note: "Các giao dịch đang theo đuổi theo từng giai đoạn" },
    CuratedPair { en: "pipeline", vi: "đường ống dẫn", domain: "casual", note: "Ống dẫn dầu, khí hoặc nước" },
    CuratedPair { en: "deck", vi: "bộ slide thuyết trình (pitch deck)", domain: "business", note: "Tài liệu trình chiếu cho đối tác/nhà đầu tư" },
    CuratedPair { en: "deck", vi: "boong tàu / bộ bài", domain: "casual", note: "Sàn tàu thủy hoặc cỗ bài tây" },
    CuratedPair { en: "bandwidth", vi: "băng thông mạng", domain: "tech", note: "Dung lượng truyền tải dữ liệu mỗi giây" },
    CuratedPair { en: "bandwidth", vi: "quỹ thời gian và nguồn lực xử lý", domain: "business", note: "Khả năng tiếp nhận thêm đầu việc của nhân sự" },
    CuratedPair { en: "ping", vi: "kiểm tra kết nối mạng (ping)", domain: "tech", note: "Gửi gói ICMP đo độ trễ tới máy chủ" },
    CuratedPair { en: "ping", vi: "nhắn hỏi nhanh", domain: "business", note: "Liên hệ ngắn gọn với đồng nghiệp" },
    CuratedPair { en: "sync", vi: "đồng bộ dữ liệu (sync)", domain: "tech", note: "Đồng bộ trạng thái giữa hai nguồn" },
    CuratedPair { en: "sync", vi: "họp đồng bộ nhanh", domain: "business", note: "Cuộc họp ngắn cập nhật tiến độ" },
    CuratedPair { en: "deliverable", vi: "sản phẩm bàn giao", domain: "business", note: "Kết quả hữu hình phải giao theo hợp đồng" },
    CuratedPair { en: "circle back", vi: "quay lại trao đổi sau", domain: "business", note: "Xem xét lại vấn đề ở thời điểm phù hợp hơn" },
    CuratedPair { en: "touch base", vi: "trao đổi cập nhật nhanh", domain: "business", note: "Liên lạc ngắn để nắm tình hình" },
    // --- MORE TECH / SYSTEM ---
    CuratedPair { en: "window", vi: "cửa sổ ứng dụng / cửa sổ trượt", domain: "tech", note: "Khung giao diện hoặc sliding window" },
    CuratedPair { en: "window", vi: "cửa sổ", domain: "casual", note: "Ô cửa trên tường nhà" },
    CuratedPair { en: "window", vi: "khung thời gian giao dịch", domain: "finance", note: "Khoảng thời gian mở lệnh hợp lệ" },
    CuratedPair { en: "root", vi: "quyền quản trị tối cao / thư mục gốc", domain: "tech", note: "Root user hoặc thư mục `/` đầu hệ thống tệp" },
    CuratedPair { en: "root", vi: "rễ cây / nguồn gốc", domain: "casual", note: "Phần rễ dưới đất hoặc căn nguyên" },
    CuratedPair { en: "node", vi: "nút mạng / nút cấu trúc (node)", domain: "tech", note: "Máy trạm trong cụm hoặc phần tử cây/đồ thị" },
    CuratedPair { en: "node", vi: "mấu cây / hạch", domain: "academic", note: "Điểm phình trên thân cây hoặc cơ thể" },
    CuratedPair { en: "queue", vi: "hàng đợi xử lý (queue)", domain: "tech", note: "Cấu trúc FIFO hoặc message queue" },
    CuratedPair { en: "queue", vi: "xếp hàng", domain: "casual", note: "Hàng người đứng chờ theo thứ tự" },
    CuratedPair { en: "stack", vi: "ngăn xếp / bộ công nghệ (stack)", domain: "tech", note: "Cấu trúc LIFO hoặc tập hợp công nghệ dự án" },
    CuratedPair { en: "stack", vi: "chồng (sách, đĩa)", domain: "casual", note: "Các vật xếp chồng lên nhau" },
    CuratedPair { en: "token", vi: "mã xác thực (token)", domain: "tech", note: "Chuỗi ký tự đại diện phiên đăng nhập/API" },
    CuratedPair { en: "token", vi: "thẻ xèng / vật làm tin", domain: "casual", note: "Đồng xu trò chơi hoặc kỷ vật" },
    CuratedPair { en: "token", vi: "tài sản số hóa (token)", domain: "finance", note: "Đơn vị giá trị phát hành trên sổ cái" },
    CuratedPair { en: "session", vi: "phiên làm việc (session)", domain: "tech", note: "Khoảng thời gian tương tác được duy trì trạng thái" },
    CuratedPair { en: "session", vi: "phiên giao dịch", domain: "finance", note: "Phiên khớp lệnh trên sàn chứng khoán" },
    CuratedPair { en: "session", vi: "buổi họp / buổi học", domain: "casual", note: "Một ca sinh hoạt hoặc làm việc" },
    CuratedPair { en: "stream", vi: "luồng dữ liệu liên tục (stream)", domain: "tech", note: "Truyền nhận dữ liệu theo từng mảnh thời gian thực" },
    CuratedPair { en: "stream", vi: "dòng suối", domain: "casual", note: "Dòng nước tự nhiên nhỏ chảy" },
    CuratedPair { en: "stream", vi: "dòng tiền (cash stream)", domain: "finance", note: "Dòng thu nhập đều đặn theo thời gian" },
    CuratedPair { en: "query", vi: "truy vấn dữ liệu (query)", domain: "tech", note: "Câu lệnh tìm kiếm hoặc lấy dữ liệu SQL" },
    CuratedPair { en: "query", vi: "câu hỏi thắc mắc", domain: "business", note: "Yêu cầu làm rõ thông tin" },
    CuratedPair { en: "match", vi: "khớp mẫu / so khớp (match)", domain: "tech", note: "Pattern matching hoặc tìm kết quả trùng khớp" },
    CuratedPair { en: "match", vi: "khớp lệnh giao dịch", domain: "finance", note: "Ghép lệnh mua và lệnh bán thành công" },
    CuratedPair { en: "match", vi: "trận đấu / que diêm", domain: "casual", note: "Trận thể thao hoặc que diêm bật lửa" },
    CuratedPair { en: "charge", vi: "sạc pin / điện tích", domain: "tech", note: "Nạp điện năng cho thiết bị" },
    CuratedPair { en: "charge", vi: "phí dịch vụ / tính phí", domain: "finance", note: "Khoản tiền phải thanh toán" },
    CuratedPair { en: "charge", vi: "cáo buộc / phụ trách", domain: "business", note: "Chịu trách nhiệm quản lý hoặc buộc tội" },
    CuratedPair { en: "log", vi: "nhật ký hệ thống (log)", domain: "tech", note: "Tệp ghi lại sự kiện và lỗi khi chạy" },
    CuratedPair { en: "log", vi: "khúc gỗ", domain: "casual", note: "Thân cây gỗ đã chặt" },
    CuratedPair { en: "monitor", vi: "giám sát hệ thống / màn hình", domain: "tech", note: "Theo dõi chỉ số vận hành hoặc màn hình máy tính" },
    CuratedPair { en: "monitor", vi: "lớp trưởng / theo dõi", domain: "casual", note: "Quan sát tiến độ" },
    CuratedPair { en: "shell", vi: "trình bao dòng lệnh (shell)", domain: "tech", note: "Giao diện thực thi lệnh hệ điều hành" },
    CuratedPair { en: "shell", vi: "vỏ sò / vỏ ốc", domain: "casual", note: "Lớp vỏ cứng bên ngoài" },
    CuratedPair { en: "shell", vi: "công ty bình phong (shell company)", domain: "finance", note: "Pháp nhân không có hoạt động thực chất" },
    CuratedPair { en: "mount", vi: "gắn kết hệ thống tệp (mount)", domain: "tech", note: "Ánh xạ ổ đĩa hoặc phân vùng vào thư mục" },
    CuratedPair { en: "mount", vi: "ngọn núi / gắn lên giá", domain: "casual", note: "Đỉnh núi hoặc lắp đặt lên khung" },
    CuratedPair { en: "fork", vi: "nhân bản tách nhánh dự án (fork)", domain: "tech", note: "Tạo bản sao mã nguồn để phát triển độc lập" },
    CuratedPair { en: "fork", vi: "cái nĩa / ngã ba đường", domain: "casual", note: "Dụng cụ ăn uống hoặc chỗ rẽ" },
    CuratedPair { en: "clone", vi: "nhân bản kho mã nguồn (clone)", domain: "tech", note: "Tạo bản sao hoàn chỉnh từ kho lưu trữ" },
    CuratedPair { en: "clone", vi: "nhân bản vô tính", domain: "academic", note: "Sinh vật có bộ gen giống hệt bản gốc" },
    CuratedPair { en: "flag", vi: "cờ đánh dấu / tham số bật tắt (flag)", domain: "tech", note: "Biến boolean hoặc feature flag điều khiển luồng" },
    CuratedPair { en: "flag", vi: "lá cờ", domain: "casual", note: "Quốc kỳ hoặc cờ hiệu" },
    CuratedPair { en: "case", vi: "tình huống kiểm thử / kiểu viết hoa thường", domain: "tech", note: "Test case hoặc camelCase / snake_case" },
    CuratedPair { en: "case", vi: "vụ án / hồ sơ", domain: "academic", note: "Hồ sơ pháp lý hoặc ca bệnh nghiên cứu" },
    CuratedPair { en: "case", vi: "hộp đựng / trường hợp", domain: "casual", note: "Vỏ bọc hoặc tình huống thường ngày" },
    CuratedPair { en: "sentence", vi: "câu văn", domain: "casual", note: "Đơn vị ngôn ngữ trọn vẹn ý" },
    CuratedPair { en: "sentence", vi: "bản án / mức án", domain: "academic", note: "Phán quyết hình phạt của tòa án" },
    CuratedPair { en: "court", vi: "tòa án", domain: "academic", note: "Cơ quan xét xử tư pháp" },
    CuratedPair { en: "court", vi: "sân đấu (tennis / bóng rổ)", domain: "casual", note: "Mặt sân thể thao có vạch kẻ" },
    CuratedPair { en: "spring", vi: "mùa xuân / lò xo", domain: "casual", note: "Mùa đầu năm hoặc cuộn kim loại đàn hồi" },
    CuratedPair { en: "spring", vi: "suối nguồn", domain: "academic", note: "Mạch nước ngầm tự nhiên" },
    CuratedPair { en: "plant", vi: "thực vật / cây xanh", domain: "casual", note: "Cây cối nói chung" },
    CuratedPair { en: "plant", vi: "nhà máy sản xuất", domain: "business", note: "Cơ sở công nghiệp chế tạo" },
    CuratedPair { en: "execution", vi: "quá trình thực thi lệnh", domain: "tech", note: "Chạy mã lệnh trên CPU" },
    CuratedPair { en: "execution", vi: "khớp lệnh giao dịch", domain: "finance", note: "Hoàn tất giao dịch mua/bán trên sàn" },
    CuratedPair { en: "execution", vi: "triển khai thực hiện kế hoạch", domain: "business", note: "Năng lực đưa chiến lược vào thực tế" },
    CuratedPair { en: "release", vi: "phát hành phiên bản mới (release)", domain: "tech", note: "Đóng gói và công bố bản phần mềm chính thức" },
    CuratedPair { en: "release", vi: "thông cáo báo chí / giải phóng", domain: "business", note: "Công bố thông tin chính thức" },
    CuratedPair { en: "library", vi: "thư viện mã nguồn (library)", domain: "tech", note: "Tập hợp hàm tái sử dụng trong lập trình" },
    CuratedPair { en: "library", vi: "thư viện sách", domain: "casual", note: "Nơi lưu giữ và cho mượn sách" },
    CuratedPair { en: "driver", vi: "trình điều khiển thiết bị (driver)", domain: "tech", note: "Phần mềm giúp OS giao tiếp với phần cứng" },
    CuratedPair { en: "driver", vi: "tài xế / động lực tăng trưởng", domain: "business", note: "Người lái xe hoặc nhân tố thúc đẩy doanh thu" },
    CuratedPair { en: "package", vi: "gói phần mềm (package)", domain: "tech", note: "Đơn vị phân phối thư viện/mô-đun" },
    CuratedPair { en: "package", vi: "gói đãi ngộ / kiện hàng", domain: "business", note: "Gói lương thưởng hoặc bưu kiện" },
    CuratedPair { en: "environment", vi: "môi trường chạy phần mềm (env)", domain: "tech", note: "Production, staging hoặc development" },
    CuratedPair { en: "environment", vi: "môi trường tự nhiên", domain: "casual", note: "Không gian thiên nhiên xung quanh" },
    CuratedPair { en: "environment", vi: "môi trường kinh doanh", domain: "business", note: "Bối cảnh thị trường và pháp lý" },
    CuratedPair { en: "record", vi: "bản ghi dữ liệu (record)", domain: "tech", note: "Một hàng dữ liệu hoặc cấu trúc struct" },
    CuratedPair { en: "record", vi: "hồ sơ chứng từ", domain: "business", note: "Tài liệu lưu trữ chính thức" },
    CuratedPair { en: "record", vi: "đĩa nhạc / kỷ lục / ghi âm", domain: "casual", note: "Thành tích cao nhất hoặc thu âm" },
    CuratedPair { en: "view", vi: "khung nhìn giao diện / bảng ảo (view)", domain: "tech", note: "Thành phần UI hoặc SQL view" },
    CuratedPair { en: "view", vi: "phong cảnh / quan điểm", domain: "casual", note: "Tầm nhìn hoặc góc nhìn cá nhân" },
];

/// Đổ kho từ vựng đa nghĩa chọn lọc (cả 2 chiều en_vi và vi_en) kèm ví dụ đối chiếu ngữ cảnh.
pub fn import_curated_context(writer: &mut DictWriter<'_>) -> Result<usize> {
    let mut count = 0usize;
    for pair in CURATED_PAIRS {
        // Bỏ phần giải thích trong ngoặc nếu dùng làm từ đích thay thế trực tiếp khi cần
        writer.insert_domain_term(pair.en, pair.vi, "en_vi", pair.domain, pair.note)?;

        // Tạo chiều ngược vi -> en (làm sạch phần chú giải ngoặc đơn của tiếng Việt để tra ngược)
        let vi_clean = strip_paren_hint(pair.vi);
        if !vi_clean.is_empty() {
            writer.insert_domain_term(vi_clean, pair.en, "vi_en", pair.domain, pair.note)?;
        }

        // Bổ sung sense vào bảng chính để khi người dùng tra từ đó cũng thấy rõ nhãn ngữ cảnh
        let eid_en = writer.upsert_entry(
            pair.en,
            "en_vi",
            "",
            "",
            "",
            "ContextLexicon",
            pair.domain,
            &[],
            &[],
            10_000,
        )?;
        writer.insert_sense(
            eid_en,
            "ngữ cảnh",
            pair.domain,
            &format!("{} — {}", pair.vi, pair.note),
            "ContextLexicon",
            5,
        )?;

        if !vi_clean.is_empty() {
            let eid_vi = writer.upsert_entry(
                vi_clean,
                "vi_en",
                "",
                "",
                "",
                "ContextLexicon",
                pair.domain,
                &[],
                &[],
                10_000,
            )?;
            writer.insert_sense(
                eid_vi,
                "ngữ cảnh",
                pair.domain,
                &format!("{} — {}", pair.en, pair.note),
                "ContextLexicon",
                5,
            )?;
        }

        count += 1;
    }

    // Thêm một số cặp ví dụ minh họa đối chiếu đa ngữ cảnh trực tiếp
    let sample_examples = [
        (
            "bank",
            "en_vi",
            "finance",
            "I need to visit the bank to deposit a check.",
            "Tôi cần đến ngân hàng để gửi một tấm séc.",
        ),
        (
            "bank",
            "en_vi",
            "casual",
            "We sat on the grassy bank of the river.",
            "Chúng tôi ngồi trên bờ cỏ bên sông.",
        ),
        (
            "branch",
            "en_vi",
            "tech",
            "Please create a new branch before merging your code.",
            "Vui lòng tạo một nhánh mới trước khi hợp nhất mã nguồn.",
        ),
        (
            "branch",
            "en_vi",
            "business",
            "Our company opened a new branch in Ho Chi Minh City.",
            "Công ty chúng tôi vừa mở một chi nhánh mới tại TP. Hồ Chí Minh.",
        ),
        (
            "commit",
            "en_vi",
            "tech",
            "Write a clear message for every Git commit.",
            "Hãy viết mô tả rõ ràng cho mỗi lần ghi nhận thay đổi Git.",
        ),
        (
            "commit",
            "en_vi",
            "business",
            "We commit to delivering the project on schedule.",
            "Chúng tôi cam kết bàn giao dự án đúng tiến độ.",
        ),
        (
            "interest",
            "en_vi",
            "finance",
            "The central bank raised the interest rate by 0.5%.",
            "Ngân hàng trung ương đã tăng lãi suất thêm 0,5%.",
        ),
        (
            "interest",
            "en_vi",
            "casual",
            "She has a strong interest in photography.",
            "Cô ấy có niềm yêu thích đặc biệt với nhiếp ảnh.",
        ),
        (
            "issue",
            "en_vi",
            "tech",
            "Can you reproduce this issue on the staging server?",
            "Bạn có thể tái hiện lỗi này trên máy chủ thử nghiệm không?",
        ),
        (
            "issue",
            "en_vi",
            "finance",
            "The firm will issue corporate bonds next quarter.",
            "Doanh nghiệp sẽ phát hành trái phiếu doanh nghiệp vào quý tới.",
        ),
    ];

    for (word, dir, dom, src_txt, tgt_txt) in sample_examples {
        let eid = writer.upsert_entry(
            word,
            dir,
            "",
            "",
            "",
            "ContextLexicon",
            dom,
            &[],
            &[],
            5_000,
        )?;
        writer.insert_example(eid, None, src_txt, tgt_txt, dir, dom, "ContextLexicon")?;
    }

    Ok(count)
}

fn strip_paren_hint(s: &str) -> &str {
    if let Some(idx) = s.find('(') {
        s[..idx].trim()
    } else {
        s.split('/').next().unwrap_or(s).trim()
    }
}
