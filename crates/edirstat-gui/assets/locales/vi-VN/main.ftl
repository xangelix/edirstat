# Menu Bar Dropdowns
file = Tệp
view = Xem
help = Trợ giúp

# Menu Bar Actions
new-scan = 🔍 Quét mới
save-snapshot = 💾 Lưu bản chụp nhanh
load-snapshot = 📂 Mở bản chụp nhanh

# Menu Bar Status
idle = Rảnh

# View Menu Options
monospace-paths = 🅰 Đường dẫn đơn cách
highlight-duplicates = ✨ Tô sáng tệp trùng lặp
treemap-borders = 🔳 Viền treemap
treemap-style =  Kiểu treemap
treemap-classic = Cổ điển
treemap-style-flat = Phẳng
treemap-style-vertical = Chuyển màu dọc
treemap-style-offset-vertical = Chuyển màu dọc lệch
treemap-style-diagonal = Chuyển màu chéo
treemap-style-cushion = Tô bóng đệm
deletion-confirmation = 🗑 Xác nhận khi xóa
trash-confirmation = ♻ Xác nhận khi chuyển vào Thùng Rác
time-format = 🕒 Định dạng thời gian
size-metric = 💽 Kích thước
size-on-disk = Kích thước trên đĩa
size-logical = Kích thước logic
language = 💬 Ngôn ngữ
layout-mode = Chế độ bố cục:
classic-layout = Bố cục cổ điển
windirstat-layout = Bố cục WinDirStat
vis-mode-treemap = 🔲 Treemap
vis-mode-plots = 📊 Biểu đồ
select-plot-label = Chọn biểu đồ:
vis-mode-deduplicator = 👥 Trình tìm tệp trùng lặp

# Panel Toggles
toggle-left-panel = { $collapsed ->
    [true] ▶ Hiện bảng bên trái
   *[false] ◀ Ẩn bảng bên trái
}

toggle-right-panel = { $collapsed ->
    [true] { $is_classic ->
        [true] ◀ Hiện bảng bên phải
       *[false] ▶ Hiện bảng phần mở rộng
    }
   *[false] { $is_classic ->
        [true] ▶ Ẩn bảng bên phải
       *[false] ◀ Ẩn bảng phần mở rộng
    }
}

collapse-all = ⏏ Thu gọn tất cả
about = ℹ Giới thiệu
web-not-available = Tính năng không khả dụng trong phiên bản web

# Status Indicators
scanning-disk = Đang quét đĩa...
scan-complete = ✓ Quét hoàn tất
scan-cancelled = Đã hủy quét
worker-threads = ⚡ { $count } luồng làm việc
worker-threads-hover = Số nhân CPU song song, theo cơ chế work-stealing, được cấp phát cho việc duyệt thư mục.

# Stats Panel (Bottom)
directories-count = Thư mục: { $count }
files-count = Tệp: { $count }
total-size = { $size }
elapsed-time = Thời gian: { $time }
scan-speed = Tốc độ: { $speed }/s

# Selection Info

# Plot Types
plot-size-distribution = 📊 Phân bố kích thước tệp
plot-age-size = 🌌 Tuổi tệp so với kích thước tệp
plot-dir-composition = 🍰 Thành phần thư mục
plot-extension-boxplot = 📦 Kích thước tệp theo phần mở rộng
plot-temporal-timeline = ⏱ Dòng thời gian liên kết
plot-deduplicator-waste = 👥 Dung lượng lãng phí do trùng lặp theo phần mở rộng

# --- Deduplicator Strings ---
dedup-desc = Tìm và xóa an toàn các tệp giống hệt nhau từng byte bằng hàm băm BLAKE3 an toàn về mặt mật mã.
dedup-how-it-works = ℹ Cách hoạt động
dedup-min-size = Kích thước tệp tối thiểu:
dedup-ignore-system = Bỏ qua tệp hệ thống
dedup-ignore-hidden = Bỏ qua tệp ẩn
dedup-start-scan = ⚡ Bắt đầu quét loại bỏ trùng lặp
dedup-scan-first = Vui lòng quét một thư mục trước.
dedup-cancelled-msg = Quá trình quét đã bị hủy. Hãy bắt đầu một lượt quét mới để tìm tệp trùng lặp.
dedup-analyzing = Đang phân tích tệp...
dedup-no-duplicates = Không tìm thấy nhóm trùng lặp nào. Hãy thử giảm Kích thước tệp tối thiểu hoặc quét một thư mục khác.
no-permission = Không có quyền
hardlink-badge = Liên kết cứng
dedup-select-items = 🎯 Chọn mục...
dedup-select-all-but-oldest = 🎯 Tất cả trừ cũ nhất
dedup-select-all-but-newest = 🎯 Tất cả trừ mới nhất
dedup-select-all-but-shortest = 🎯 Tất cả trừ đường dẫn ngắn nhất
dedup-select-all-but-rootmost = 🎯 Tất cả trừ gần gốc nhất
dedup-select-all-but-longest = 🎯 Tất cả trừ đường dẫn dài nhất
dedup-pref-dir-pattern = Mẫu thư mục ưu tiên:
dedup-select-all-but-pref = 🎯 Tất cả trừ thư mục ưu tiên
dedup-clear-selection = ❌ Bỏ chọn
dedup-link-menu = 🔗 Liên kết... ({ $count } tệp)
dedup-link-menu-disabled = 🔗 Liên kết... (0 tệp)
dedup-link-hardlinks = 🔗 Thay thế mục đã chọn bằng liên kết cứng
dedup-link-softlinks = 🔗 Thay thế mục đã chọn bằng liên kết mềm
dedup-remove-menu = 🗑 Xóa... ({ $count } tệp, { $size })
dedup-remove-menu-disabled = 🗑 Xóa... (0 tệp)
dedup-remove-trash = ♻ Chuyển mục đã chọn vào Thùng Rác
dedup-remove-delete = 🗑 Xóa vĩnh viễn mục đã chọn
dedup-warning-title = ⚠ CẢNH BÁO MẤT DỮ LIỆU
dedup-warning-desc = Xóa tất cả các phiên bản của { $count } tệp
dedup-warning-no-original = Sẽ không còn lại bản gốc nào:
dedup-warning-details = Bạn đã đánh dấu cả bản gốc lẫn tất cả các bản sao trùng lặp của các tệp liệt kê bên dưới. Việc xóa chúng có thể dẫn đến mất dữ liệu vĩnh viễn:
dedup-cancel-hover = Nhấp để hủy quét
scan-cancel-hover = Nhấp để hủy quét
dedup-current-label = Hiện tại
dedup-phase1-size = Giai đoạn 1/7: Đang nhóm tất cả tệp đã quét theo kích thước...
dedup-phase1-filter = Giai đoạn 1/7: Đang lọc các loại trừ trên ứng viên trùng lặp...
dedup-phase2-prefix = Giai đoạn 2/7: Đang băm tiền tố tệp (4KB đầu tiên)...
dedup-phase3-midpoint = Giai đoạn 3/7: Đang băm điểm giữa tệp...
dedup-phase4-suffix = Giai đoạn 4/7: Đang băm hậu tố tệp...
dedup-phase5-multirange = Giai đoạn 5/7: Đang băm đa phạm vi các tệp lớn...
dedup-phase6-full = Giai đoạn 6/7: Đang băm BLAKE3 toàn bộ các ứng viên còn lại...
dedup-phase7-validation = Giai đoạn 7/7: Đang xác thực dấu thời gian lần cuối...
dedup-phase-finished = Hoàn tất trong { $duration }! Tìm thấy { $count } nhóm trùng lặp. Dung lượng có thể thu hồi: { $space }
dedup-scan-cancelled-with-error = Quá trình quét đã bị hủy: { $error }

# Deduplicator Table Headers
dedup-hdr-filename = Tên tệp
dedup-hdr-directory = Thư mục cha
dedup-hdr-size = Kích thước
dedup-hdr-reclaimable = Có thể thu hồi
dedup-hdr-created = Ngày tạo
dedup-hdr-modified = Ngày sửa đổi
dedup-copies-selected = (đã chọn { $count } bản sao)

# --- Explorer Details Panel ---
explorer-deselect-hover = Bỏ chọn các mục
explorer-selected-items-count = { $count } mục đã chọn
explorer-actions-title = Hành động
explorer-actions-operations = Thao tác:
explorer-action-refresh-hover = Làm mới tất cả các cây thư mục con đã chọn
explorer-grid-type = Loại:
explorer-grid-size = Kích thước:
explorer-grid-items = Mục:
explorer-grid-files = Tệp:
explorer-grid-subdirs = Thư mục con:
explorer-grid-user = Người dùng:
explorer-grid-group = Nhóm:
explorer-grid-permissions = Quyền:
explorer-grid-path = Đường dẫn đầy đủ:

# Explorer Type Names
type-symlink = Liên kết tượng trưng
type-directory = Thư mục
type-file = Tệp

# Explorer Actions
explorer-action-copy-path = 📋 Sao chép đường dẫn
explorer-action-open-file = 📄 Mở tệp
explorer-action-open-manager = 🗁 Mở trình quản lý tệp
explorer-action-refresh-subtree = 🔄 Làm mới cây thư mục con
explorer-action-move-trash = ♻ Chuyển vào Thùng Rác
explorer-action-delete-permanently = 🗑 Xóa vĩnh viễn
explorer-action-refresh-directory = 🔄 Làm mới thư mục

# Explorer Empty State
explorer-empty-state = Nhấp 'Quét mới' để khám phá dung lượng đĩa.
explorer-no-matches = Không có tên nào khớp với “{ $query }”.
choose-an-option = Chọn một tùy chọn
load-demo = 👁 Tải bản chụp nhanh minh họa mẫu
placeholder-treemap = Hệ thống tệp đã quét sẽ được trực quan hóa dưới dạng treemap tại đây.
placeholder-plots = Hệ thống tệp đã quét sẽ được vẽ biểu đồ tại đây.

# Treemap Zoom & Navigation
zoom-up = ⏶ Lên
zoom-reset = ❌ Đặt lại
zoom-to-dir = 🔍 Tập trung trong treemap
zoom-up-level = ⏶ Đi lên một cấp
zoom-empty-dir = Thư mục trống

# --- Extensions Panel ---
extensions-header = Phần mở rộng
extensions-empty = Chưa thu thập được thống kê nào.
extensions-hover-files = Tệp: { $count }

# --- Operations (Context Actions) ---
op-up-one-level = Lên một cấp
op-zoom-treemap = Tập trung trong treemap
op-refresh-entire-scan = Làm mới toàn bộ quá trình quét
op-refresh-directory = Làm mới thư mục
op-scan-folder = Quét thư mục này
op-open-file = Mở tệp
op-open-file-manager = Mở trong trình quản lý tệp
op-open-terminal = Mở Terminal tại đây
op-copy-path = Sao chép đường dẫn
op-copy-name = Sao chép tên
op-move-trash = Chuyển vào Thùng Rác
op-permanently-delete = Xóa vĩnh viễn
operation-one = Trước tiên hãy chọn đúng một mục
operation-at-least-one = Trước tiên hãy chọn ít nhất một mục

# Toast Notifications
toast-already-root = Đã ở cấp gốc
toast-navigated-up = Đã đi lên một cấp
toast-zoomed-treemap = Đã tập trung treemap vào thư mục
toast-refreshing-scan = Đang làm mới toàn bộ quá trình quét...
toast-refreshing-dir = Đang làm mới thư mục đã chọn...
toast-opened-file = Đã mở: { $path }
toast-failed-open-file = Không thể mở tệp: { $error }
toast-opened-manager = Đã mở trong trình quản lý tệp: { $path }
toast-failed-open-manager = Không thể mở trong trình quản lý tệp: { $error }
toast-opened-terminal = Đã mở terminal tại: { $path }
toast-failed-open-terminal = Không thể mở terminal: { $error }
toast-copied-paths = Đã sao chép { $count } đường dẫn vào clipboard
toast-copied-names = Đã sao chép { $count } tên vào clipboard

# --- Modals ---
modal-remember-confirmation = Ghi nhớ xác nhận cho tất cả các tệp và thư mục trong tương lai
modal-process-multiple = Bạn sắp xử lý { $count } tệp/mục:
modal-process-single = Bạn sắp xử lý đường dẫn sau:
# Confirm Deletion/Trash/Link Modals
modal-delete-title = ⚠ CẢNH BÁO XÓA VĨNH VIỄN
modal-delete-header = ⚠ Cảnh báo xóa vĩnh viễn!
modal-delete-info = Tổng dung lượng: { $size }
modal-delete-warning = Đây là thao tác xóa đệ quy. Tất cả tệp, thư mục và thư mục con trong (các) đường dẫn đã chọn sẽ bị xóa vĩnh viễn và không thể khôi phục (bỏ qua Thùng Rác).
modal-delete-checkbox = Tôi hiểu rằng các tệp sẽ bị xóa vĩnh viễn và không thể khôi phục.
modal-delete-confirm = 🗑 Vâng, xóa vĩnh viễn

modal-trash-title = ♻ CHUYỂN VÀO THÙNG RÁC
modal-trash-header = ♻ Chuyển vào Thùng Rác
modal-trash-info = Tổng dung lượng: { $size }
modal-trash-warning = Thao tác này sẽ chuyển (các) đường dẫn đã chọn cùng toàn bộ nội dung của chúng vào Thùng Rác của hệ thống, nơi chúng có thể được khôi phục hoặc xóa vĩnh viễn sau.
modal-trash-checkbox = Tôi xác nhận muốn chuyển mục này vào Thùng Rác.
modal-trash-confirm = ♻ Vâng, chuyển vào Thùng Rác

modal-delete-duplicates-title = ⚠ CẢNH BÁO LOẠI BỎ TRÙNG LẶP VĨNH VIỄN
modal-delete-duplicates-header = ⚠ Cảnh báo xóa vĩnh viễn tệp trùng lặp!
modal-delete-duplicates-info = Tổng dung lượng sẽ thu hồi: { $size }
modal-delete-duplicates-warning = Tất cả tệp đã chọn sẽ bị xóa vĩnh viễn và không thể khôi phục (bỏ qua Thùng Rác).
modal-delete-duplicates-checkbox = Tôi hiểu rằng các tệp sẽ bị xóa vĩnh viễn và không thể khôi phục.
modal-delete-duplicates-confirm = 🗑 Vâng, xóa vĩnh viễn mục đã chọn

modal-trash-duplicates-title = ♻ CHUYỂN TỆP TRÙNG LẶP VÀO THÙNG RÁC
modal-trash-duplicates-header = ♻ Chuyển tệp trùng lặp vào Thùng Rác
modal-trash-duplicates-info = Tổng dung lượng sẽ thu hồi: { $size }
modal-trash-duplicates-warning = Tất cả tệp đã chọn sẽ được chuyển vào Thùng Rác.
modal-trash-duplicates-checkbox = Tôi xác nhận muốn chuyển các tệp này vào Thùng Rác.
modal-trash-duplicates-confirm = ♻ Vâng, chuyển mục đã chọn vào Thùng Rác

modal-hardlink-duplicates-title = 🔗 THAY THẾ TỆP TRÙNG LẶP BẰNG LIÊN KẾT CỨNG
modal-hardlink-duplicates-header = 🔗 Thay thế tệp trùng lặp bằng liên kết cứng
modal-hardlink-duplicates-info = Tổng số tệp cần xử lý: { $count }. Dung lượng ảo tích lũy: { $size }
modal-hardlink-duplicates-warning = Thao tác này sẽ xóa các tệp trùng lặp đã chọn và thay thế chúng bằng các liên kết cứng ở cấp hệ thống tệp trỏ đến tệp gốc còn lại trong mỗi nhóm. Điều này giữ nguyên các tệp về mặt hiển thị đồng thời giải phóng dung lượng lưu trữ vật lý thực tế.
modal-hardlink-duplicates-checkbox = Tôi xác nhận muốn thay thế các tệp đã chọn bằng liên kết cứng.
modal-hardlink-duplicates-confirm = 🔗 Vâng, thay bằng liên kết cứng

modal-softlink-duplicates-title = 🔗 THAY THẾ TỆP TRÙNG LẶP BẰNG LIÊN KẾT MỀM
modal-softlink-duplicates-header = 🔗 Thay thế tệp trùng lặp bằng liên kết mềm
modal-softlink-duplicates-info = Tổng số tệp cần xử lý: { $count }. Dung lượng ảo tích lũy: { $size }
modal-softlink-duplicates-warning = Thao tác này sẽ xóa các tệp trùng lặp đã chọn và thay thế chúng bằng các liên kết mềm (liên kết tượng trưng) ở cấp hệ thống tệp trỏ đến tệp gốc còn lại trong mỗi nhóm. Điều này giữ nguyên các tệp về mặt hiển thị đồng thời giải phóng dung lượng lưu trữ vật lý thực tế.
modal-softlink-duplicates-checkbox = Tôi xác nhận muốn thay thế các tệp đã chọn bằng liên kết mềm.
modal-softlink-duplicates-confirm = 🔗 Vâng, thay bằng liên kết mềm

# Path Does Not Exist Modal
modal-path-not-exist-title = ❌ Đường dẫn không tồn tại!
modal-path-not-exist-msg = Lỗi: Đường dẫn bạn đang cố xóa không tồn tại trên đĩa.
modal-close-btn = Đóng
modal-details-label = Chi tiết: 
modal-cancel-btn = Hủy

# Elevation Recommended Modal
modal-elevation-title = ⚠ Khuyến nghị nâng quyền
modal-elevation-desc = eDirStat chạy với quyền người dùng chuẩn theo mặc định. Tuy nhiên, Windows hạn chế nghiêm ngặt quyền truy cập handle đĩa vật lý thô chỉ dành cho tài khoản quản trị viên.
modal-elevation-mft-disabled = Trình điều khiển MFT NTFS của Windows đã bị tắt
modal-elevation-mft-desc = Nếu không có quyền quản trị, trình quét MFT truy cập đĩa trực tiếp không thể khởi tạo. Việc phân tích tệp sẽ sử dụng trình điều khiển duyệt thư mục chuẩn dự phòng, làm giảm hiệu suất quét tới 20 lần.
modal-elevation-relaunch-prompt = Bạn có muốn khởi chạy lại ứng dụng với quyền Quản trị viên ngay bây giờ không?
modal-elevation-continue-std = Tiếp tục với tư cách Người dùng chuẩn
modal-elevation-relaunch-btn = 🛡 Khởi chạy lại với quyền Quản trị

# About Modal
modal-about-title = ℹ Giới thiệu eDirStat
modal-about-author = Tác giả: Cody Wyatt Neiman (xangelix) <neiman@cody.to>
modal-about-license-btn = 📜 Giấy phép (MIT)
modal-about-desc1 = Công cụ phân tích dung lượng đĩa và loại bỏ trùng lặp hiệu năng cao được xây dựng bằng Rust.
modal-about-desc2 = Có khả năng duyệt thư mục song song theo cơ chế work-stealing, bản chụp nhanh nén với giải tuần tự hóa bố cục không cần phân tích cú pháp, và các treemap tương tác, phản hồi nhanh.
modal-about-desc3 = Trình loại bỏ trùng lặp tích hợp chạy một quy trình băm mật mã nhiều giai đoạn để tách biệt an toàn các nhóm trùng lặp, tính toán dung lượng có thể thu hồi và tôn trọng các liên kết cứng cấp hệ thống.
modal-about-licenses-btn = Xem giấy phép mã nguồn mở
modal-about-version = v{ $version }

# How Deduplication Works Modal
modal-how-dedup-title = ℹ Cách hoạt động của loại bỏ trùng lặp
modal-how-dedup-desc1 = Thay vì so sánh trực tiếp byte của mọi tệp (đòi hỏi các lượt quét từng cặp O(N²) chậm chạp), hệ thống này sử dụng một quy trình 7 giai đoạn được tối ưu hóa cao để xác định nội dung giống hệt nhau một cách an toàn và hiệu quả.
modal-how-dedup-pipeline-title = Quy trình 7 giai đoạn:
modal-how-dedup-why-title = Tại sao như vậy là đủ?
modal-how-dedup-why-desc1 = Bộ lọc nhiều giai đoạn này đảm bảo chỉ những tệp có kích thước, tiền tố, điểm giữa, hậu tố và các mẫu khối phân tán giống hệt nhau mới được đọc toàn bộ. Cuối cùng, việc so sánh hàm băm mật mã BLAKE3 256-bit mang lại mức độ an toàn ngang với các giao thức truyền tải bảo mật cấp công nghiệp, loại bỏ nhu cầu so sánh từng byte theo cặp chậm chạp.

# How Deduplication Works Steps
modal-how-dedup-step1-title = 1. Phân vùng theo kích thước
modal-how-dedup-step1-desc = Các tệp được nhóm theo kích thước chính xác tính bằng byte. Bất kỳ tệp nào có kích thước duy nhất sẽ bị loại bỏ ngay lập tức, bỏ qua hoàn toàn I/O đĩa.
modal-how-dedup-step2-title = 2. Băm tiền tố
modal-how-dedup-step2-desc = 4KB đầu tiên của các ứng viên còn lại được băm. Điều này nhanh chóng lọc ra các tệp có tiêu đề hoặc định dạng siêu dữ liệu khác nhau.
modal-how-dedup-step3-title = 3. Băm điểm giữa
modal-how-dedup-step3-desc = Một khối 4KB từ trung tâm của các tệp còn lại được băm, phát hiện các khác biệt cấu trúc bên trong.
modal-how-dedup-step4-title = 4. Băm hậu tố
modal-how-dedup-step4-desc = 4KB dữ liệu cuối cùng được băm. Điều này rất hiệu quả trong việc xác định khác biệt ở nội dung hoặc siêu dữ liệu cuối tệp.
modal-how-dedup-step5-title = 5. Băm đa phạm vi
modal-how-dedup-step5-desc = Các tệp lớn (trên 100MB) được lấy mẫu khối định kỳ trên toàn bộ chiều dài để xác minh tính nhất quán của nội dung mà không cần đọc toàn bộ tệp.
modal-how-dedup-step6-title = 6. Băm BLAKE3 toàn bộ
modal-how-dedup-step6-desc = Đối với các ứng viên còn lại, một hàm băm mật mã BLAKE3 toàn bộ được tính toán. Nhờ khả năng chống va chạm cao của không gian 256-bit, các hàm băm trùng khớp cho thấy khả năng hai tệp khác nhau là nhỏ đến mức phi thực tế, cung cấp bằng chứng nhận dạng rất đáng tin cậy mà không cần so sánh từng cặp.
modal-how-dedup-step7-title = 7. Xác thực dấu thời gian
modal-how-dedup-step7-desc = Ngay trước khi hiển thị hoặc thực thi bất kỳ hành động loại bỏ trùng lặp nào, ứng dụng xác minh dấu thời gian của các tệp trên đĩa để bảo vệ khỏi các thay đổi đã xảy ra kể từ khi tạo bản chụp nhanh.

# Open Source Licenses Modal
modal-licenses-title = 📜 Giấy phép mã nguồn mở
modal-licenses-tab-app = eDirStat (MIT)
modal-licenses-tab-deps = Thư viện bên thứ ba
modal-licenses-app-desc = eDirStat là phần mềm nguồn mở được phân phối theo Giấy phép MIT:
modal-licenses-desc = Các thư viện và crate bên thứ ba sau đây được sử dụng trong ứng dụng này:
modal-licenses-copy-btn = 📋 Sao chép giấy phép
modal-licenses-copy-all-btn = 📋 Sao chép giấy phép

# Processing Modal
modal-processing-title = ⏳ Đang xử lý...
modal-processing-deletion = Đang xóa tệp và thư mục...
modal-processing-trash = Đang chuyển tệp và thư mục vào Thùng Rác...
modal-processing-hardlink = Đang thay thế tệp trùng lặp bằng liên kết cứng...
modal-processing-softlink = Đang thay thế tệp trùng lặp bằng liên kết mềm...

# Explorer Column Headers
explorer-hdr-name = Tên
explorer-hdr-percentage = Phần trăm
explorer-hdr-size = Kích thước
explorer-hdr-items = Mục
explorer-hdr-files = Tệp
explorer-hdr-subdirs = Thư mục con
explorer-hdr-created = Ngày tạo
explorer-hdr-modified = Ngày sửa đổi

# Update Checker
update-checking = Đang kiểm tra cập nhật...
update-available = Đã có phiên bản mới { $version }!
update-up-to-date = Bạn đang dùng phiên bản mới nhất
update-failed = Kiểm tra cập nhật thất bại: { $error }

# Themes
theme = 🎨 Chủ đề
theme-dark = Tối
theme-high-contrast = Độ tương phản cao
theme-light = Sáng
theme-system = Hệ thống

# New Scan Options Modal
modal-scan-options-title = Tùy chọn quét mới
modal-scan-options-header = Bắt đầu một lượt quét mới
modal-scan-options-path-label = Đường dẫn thư mục cần quét:
modal-scan-options-paste-tooltip = Dán từ clipboard
modal-scan-options-browse-tooltip = Duyệt thư mục...
modal-scan-options-scan-btn = Quét
modal-scan-options-cancel-btn = Hủy
modal-scan-options-same-filesystem = Giới hạn quét trong cùng một hệ thống tệp/ổ đĩa
modal-scan-options-drives-header = 💽 Ổ đĩa & phân vùng lưu trữ
modal-scan-options-refresh-tooltip = Làm mới ổ đĩa lưu trữ
modal-scan-options-root-system = Hệ thống gốc
modal-scan-options-selected-badge = ✅ Đã chọn
modal-scan-options-free-of = { $free } trống trong tổng số { $total }
modal-scan-options-subtitle = Chọn một ổ lưu trữ, vị trí nhanh hoặc thư mục tùy chỉnh để phân tích.
modal-scan-options-quick-access = 📍 Lối tắt truy cập nhanh
modal-scan-options-path-hint = /đường/dẫn/cần/quét
modal-scan-options-hint = ℹ Chọn một ổ đĩa ở trên hoặc nhập đường dẫn thư mục.
modal-scan-options-sandbox-auth = 🔒 Cần cấp quyền truy cập Sandbox — Nhấp Quét để cấp quyền
modal-scan-options-valid-dir = ✅ Thư mục hợp lệ — Sẵn sàng quét
modal-scan-options-points-to-file = ⚠ Đường dẫn trỏ đến một tệp — vui lòng chọn một thư mục.
modal-scan-options-dir-not-exist = ⚠ Thư mục không tồn tại trên hệ thống tệp.
quick-loc-home = 🏠 Trang chủ
quick-loc-documents = 📄 Tài liệu
quick-loc-downloads = 📥 Tải xuống
quick-loc-desktop = 🖥 Màn hình nền
quick-loc-pictures = 🖼 Hình ảnh
search-use-regex = Sử dụng biểu thức chính quy (Regex)
search-match-case = Phân biệt chữ hoa chữ thường
dedup-pref-dir-hint = VD: /home/user/Archive

file-menu-close = Đóng quá trình quét
file-menu-quit = Thoát

badge-dataless-cloud = Tệp đám mây / không chứa dữ liệu
badge-symlink = Liên kết tượng trưng
badge-special-file = Tệp đặc biệt (Pipe / Socket / Thiết bị)
badge-permission-denied = Truy cập bị từ chối

# Docker Disk Usage
vis-mode-docker = 📦 Docker
docker-desc = Mức sử dụng đĩa của Docker được cài trên máy, đọc trực tiếp từ thư mục dữ liệu trên đĩa — không cần kết nối daemon.
docker-no-install = Không phát hiện Docker nào được cài trên máy này.
docker-env-roots-title = Thư mục dữ liệu
docker-env-vmdisks-title = Đĩa máy ảo
docker-env-socket = Socket daemon:
docker-env-roots-header = Gốc dữ liệu ({ $count })
docker-env-vmdisks-header = Đĩa máy ảo ({ $count })
docker-kind-overlay2 = overlay2
docker-kind-containerd = containerd (kho ảnh)
docker-kind-unknown = bố cục không xác định
docker-kind-overlay = overlay
docker-kind-aufs = aufs
docker-kind-btrfs = btrfs
docker-kind-zfs = zfs
docker-kind-devicemapper = devicemapper
docker-kind-vfs = vfs
docker-kind-windowsfilter = windowsfilter
docker-scope-system = hệ thống
docker-scope-rootless = rootless
docker-readable = ✅ có thể đọc
docker-not-readable = ❌ không đọc được
docker-vm-size = { $apparent } hiển thị, đã cấp phát { $allocated } trên đĩa
docker-vm-note = 💽 Docker Desktop lưu toàn bộ dữ liệu trong đĩa máy ảo ở trên; không thể xác định nội dung từ máy chủ.
docker-needs-elevated = ⚠ Đã tìm thấy thư mục dữ liệu Docker nhưng không đọc được. Chạy eDirStat với quyền nâng cao (sudo hoặc quản trị viên) để phân tích.
docker-unsupported-layout = Thư mục dữ liệu Docker này dùng định dạng lưu trữ mà eDirStat chưa thể phân tích (hiện chỉ hỗ trợ overlay2).
docker-analyze = ⚡ Phân tích
docker-analyzing = Đang phân tích thư mục dữ liệu Docker...
docker-error = Kiểm kê Docker thất bại: { $error }
docker-lbl-images = Dữ liệu ảnh
docker-lbl-shared = Các lớp dùng chung
docker-lbl-unique = Dữ liệu ảnh duy nhất
docker-lbl-containers = RW container
docker-lbl-volumes = Volumes
docker-lbl-build-cache = Build Cache
docker-lbl-logs = Nhật ký container
docker-lbl-reclaimable = Có thể thu hồi
docker-section-images = Ảnh
docker-section-containers = Container
docker-section-volumes = Volumes
docker-hdr-id = ID
docker-hdr-shared = Dùng chung
docker-hdr-exclusive = Độc quyền
docker-hdr-layers = Lớp
docker-hdr-rw = Kích thước RW
docker-hdr-log = Kích thước nhật ký
docker-no-entries = Không có mục nào.
docker-warnings-title = ⚠ Cảnh báo
docker-warn-large-log = Container '{ $container }' có tệp nhật ký lớn ({ $size }).
docker-warn-unref-layer = Lớp { $cache_id } không được ảnh nào tham chiếu ({ $size } có thể thu hồi).
docker-warn-root-unreadable = Thư mục dữ liệu { $path } không đọc được (cần quyền nâng cao).
docker-warn-metadata = Sự cố siêu dữ liệu: { $detail }
docker-warn-containerd-partial = Kho image containerd đang được dùng: không thể quy kết image và layer từ đĩa (đã lên kế hoạch hỗ trợ Docker API); bảng kiểm kê này chỉ bao gồm container, log, volume và bộ nhớ đệm build.
docker-source-disk = quét đĩa
docker-source-partial = quét đĩa (một phần)
docker-source-api = API Docker
docker-collected-at = Thu thập lúc { $time }
docker-refresh = 🔄 Làm mới
docker-no-snapshot-data = Bản chụp này không có dữ liệu Docker.
docker-sandbox-unavailable = Tích hợp Docker trực tiếp không khả dụng trong phiên bản eDirStat trên App Store, nhưng bạn vẫn có thể xem lại các snapshot đã thu thập trên máy khác tại đây.
docker-delete = Xóa
docker-delete-title = Xóa image Docker
docker-delete-confirm = Xóa image Docker { $name } ({ $size }) qua daemon Docker?
docker-delete-warning = Thao tác này bỏ nhãn và xóa image qua daemon Docker. Không thể hoàn tác; các layer vẫn được image khác sử dụng sẽ được giữ lại.
docker-delete-force = Buộc xóa
docker-delete-force-hover = Xóa image kể cả khi container đang sử dụng (cờ force của daemon).
docker-deleting = Đang xóa image...
docker-delete-done = Đã xóa image { $name }: đã bỏ { $untagged } nhãn, đã xóa { $deleted } layer.
docker-delete-failed = Không thể xóa image: { $error }
docker-delete-container = Xóa container
docker-delete-volume = Xóa volume
docker-delete-container-confirm = Xóa container { $name } (layer ghi { $size }, nhật ký { $extra }) qua daemon Docker?
docker-delete-volume-confirm = Xóa volume { $name } ({ $size }) qua daemon Docker?
docker-delete-container-warning = Thao tác này xóa container vĩnh viễn qua daemon Docker. Không thể hoàn tác.
docker-delete-volume-warning = Thao tác này xóa volume và dữ liệu vĩnh viễn qua daemon Docker. Không thể hoàn tác.
docker-delete-container-force-hover = Xóa container ngay cả khi vẫn đang chạy (cờ force của daemon).
docker-delete-volume-force-hover = Xóa volume ngay cả khi container đang sử dụng (cờ force của daemon).
docker-deleting-container = Đang xóa container...
docker-deleting-volume = Đang xóa volume...
docker-delete-container-done = Đã xóa container { $name }.
docker-delete-volume-done = Đã xóa volume { $name }.
docker-delete-container-failed = Không thể xóa container: { $error }
docker-delete-volume-failed = Không thể xóa volume: { $error }
docker-hdr-created = Đã tạo
docker-hdr-refs = Refs
docker-delete-title-multi = Xóa image Docker
docker-delete-container-multi = Xóa container
docker-delete-volume-multi = Xóa volume
docker-delete-confirm-multi = Xóa { $count } image (tổng { $size }) qua daemon Docker?
docker-delete-container-confirm-multi = Xóa { $count } container (layer ghi { $size }, nhật ký { $extra } tổng) qua daemon Docker?
docker-delete-volume-confirm-multi = Xóa { $count } volume (tổng { $size }) qua daemon Docker?
docker-delete-more = ... và { $count } mục nữa
docker-delete-done-multi = Đã xóa { $count } image: đã bỏ { $untagged } nhãn, đã xóa { $deleted } layer.
docker-delete-container-done-multi = Đã xóa { $count } container.
docker-delete-volume-done-multi = Đã xóa { $count } volume.
docker-delete-partial-multi = Đã xóa { $succeeded } / { $count }, { $failed } thất bại. Lỗi đầu tiên: { $error }
badge-docker = Thư mục dữ liệu Docker
badge-docker-vm = Đĩa ảo Docker
badge-docker-area = Lưu trữ Docker { $area }

# Cleanup
vis-mode-cleanup = 🧹 Dọn dẹp
cleanup-desc = Các thư mục quen thuộc trong lần quét này có thể thu hồi dung lượng: tệp biên dịch và bộ nhớ đệm bạn có thể chuyển vào Thùng Rác, cùng bộ nhớ đệm hệ thống nên dọn bằng công cụ riêng của chúng.
cleanup-summary = { $count } vị trí có thể giải phóng { $size }
cleanup-regenerable-total = { $size } thu hồi được ngay
cleanup-tool-total = { $size } nên dọn bằng công cụ hệ thống
cleanup-tier-regenerable = Tạo lại được
cleanup-tier-tool = Công cụ hệ thống
cleanup-empty = Không có mục quen thuộc nào cần dọn trong lần quét này.
cleanup-analyzing = Đang tìm mục cần dọn trong lần quét...
cleanup-run-command = Chạy trong Terminal:
cleanup-copy = Sao chép
cleanup-copied = Đã sao chép lệnh vào bộ nhớ tạm.
cleanup-age-days = { $days } ngày
cleanup-age-fresh = Gần đây
cleanup-toast = 🗑 Tìm thấy { $size } có thể thu hồi — mở thẻ Dọn dẹp để xem.
cleanup-hdr-tier = Loại
cleanup-hdr-title = Mục
cleanup-hdr-path = Vị trí
cleanup-hdr-age = Tuổi
cleanup-hdr-action = Thao tác

# Messages, plots, and what the cleanup tab finds
toast-snapshot-loaded = Đã mở bản chụp nhanh: { $name }
toast-snapshot-saved = Đã lưu bản chụp nhanh: { $name }
toast-snapshot-load-failed = Không thể mở bản chụp nhanh: { $error }
toast-snapshot-save-failed = Không thể lưu bản chụp nhanh: { $error }
toast-trashed = Đã chuyển vào Thùng Rác: { $count }
toast-trash-failed = Không thể chuyển vào Thùng Rác: { $count }
toast-deleted = Đã xóa vĩnh viễn: { $count }
toast-delete-failed = Không thể xóa: { $count }
toast-hardlinked = Đã thay bằng liên kết cứng: { $count }
toast-softlinked = Đã thay bằng liên kết mềm: { $count }
toast-link-failed = Không thể thay bằng liên kết: { $count }
toast-permission-denied = Bị từ chối quyền: { $count }. Hãy thử chạy với quyền cao hơn.
file-dialog-all = Tất cả tệp
file-dialog-compressed = Bản chụp nhanh đã nén
file-dialog-plain = Bản chụp nhanh không nén
modal-about-privacy = Chính sách quyền riêng tư
extensions-none = (không có phần mở rộng)
plot-no-files = Không có dữ liệu tệp để vẽ.
plot-folder-empty = Thư mục đã chọn không có gì để vẽ.
plot-folder = Thư mục: { $name }
plot-other = Khác
plot-axis-children = Nội dung thư mục
plot-axis-cumulative = Kích thước tích lũy
plot-waste-no-scan = Chưa có dữ liệu về tệp trùng lặp. Hãy quét bằng Trình tìm tệp trùng lặp trước.
plot-waste-none = Không có tệp trùng lặp nào gây lãng phí dung lượng ở đây.
plot-waste-total = Tổng dung lượng lãng phí:
plot-axis-extension = Phần mở rộng tệp
plot-axis-wasted = Dung lượng lãng phí
plot-box-too-few = Không có phần mở rộng nào đủ tệp để vẽ biểu đồ hộp.
plot-axis-top-extensions = Phần mở rộng phổ biến nhất
plot-axis-size = Kích thước tệp
plot-axis-size-range = Khoảng kích thước tệp
plot-axis-count = Số tệp
plot-axis-age = Số ngày từ lần thay đổi cuối
plot-axis-space = Dung lượng đĩa
plot-axis-modified = Tệp đã sửa đổi
plot-time-empty = Không có thời gian sửa đổi để vẽ.
plot-time-hint = Hai dòng thời gian thu phóng và cuộn cùng nhau.
plot-top-files = 5.000 tệp lớn nhất
cleanup-what-cache = Bộ nhớ đệm { $name }
cleanup-what-rust = Tệp biên dịch Rust
cleanup-what-node = Gói Node.js
cleanup-what-venv = Môi trường ảo Python
cleanup-what-thumbnails = Hình thu nhỏ
cleanup-what-journal = Nhật ký systemd
cleanup-hint-command = Khôi phục bằng `{ $command }`.
cleanup-hint-download = Tải lại khi cần.
cleanup-hint-rebuild = Tạo lại khi cần.
cleanup-hint-venv = Tạo lại từ các yêu cầu của dự án.
cleanup-hint-packages = Gỡ các gói không còn được cài đặt.
cleanup-hint-journal = Giữ lại 100 MB mới nhất.

# --- The bars around the explorer and the treemap ---
filter-hint = Lọc tệp và thư mục
color-by = Tô màu theo
color-by-type = Loại
color-by-age = Tuổi
color-by-folder = Thư mục
extensions-other = Mọi thứ khác
details-bytes = { $count } byte
details-share = { $share } của lần quét này
status-selected = Đã chọn { $size }
age-month = Dưới 1 tháng
age-half-year = 1–6 tháng
age-year = 6–12 tháng
age-two-years = 1–2 năm
age-older = Trên 2 năm
age-unknown = Không có ngày
