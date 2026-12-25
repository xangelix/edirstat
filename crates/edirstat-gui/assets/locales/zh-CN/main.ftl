# Menu Bar Dropdowns
file = 文件
view = 视图
help = 帮助

# Menu Bar Actions
new-scan = 🔍 新建扫描
save-snapshot = 💾 保存快照
load-snapshot = 📂 加载快照

# Menu Bar Status
idle = 空闲

# View Menu Options
monospace-paths = 🅰 等宽路径
highlight-duplicates = ✨ 高亮重复文件
treemap-borders = 🔳 矩形树图边框
treemap-style =  矩形树图样式
treemap-classic = 经典
treemap-style-flat = 纯色
treemap-style-vertical = 垂直渐变
treemap-style-offset-vertical = 偏移垂直渐变
treemap-style-diagonal = 对角渐变
treemap-style-cushion = 软垫着色
deletion-confirmation = 🗑 删除确认
trash-confirmation = ♻ 回收站确认
time-format = 🕒 时间格式
size-metric = 💽 大小
size-on-disk = 占用空间
size-logical = 逻辑大小
language = 💬 语言
layout-mode = 布局模式：
classic-layout = 经典布局
windirstat-layout = WinDirStat 布局
vis-mode-treemap = 🔲 矩形树图
vis-mode-plots = 📊 图表
select-plot-label = 选择图表：
vis-mode-deduplicator = 👥 重复文件查找器

# Panel Toggles
toggle-left-panel = { $collapsed ->
    [true] ▶ 显示左侧面板
   *[false] ◀ 隐藏左侧面板
}

toggle-right-panel = { $collapsed ->
    [true] { $is_classic ->
        [true] ◀ 显示右侧面板
       *[false] ▶ 显示扩展名面板
    }
   *[false] { $is_classic ->
        [true] ▶ 隐藏右侧面板
       *[false] ◀ 隐藏扩展名面板
    }
}

collapse-all = ⏏ 全部折叠
about = ℹ 关于
web-not-available = 此功能在网页版中不可用

# Status Indicators
scanning-disk = 正在扫描磁盘…
scan-complete = ✓ 扫描完成
scan-cancelled = 扫描已取消
worker-threads = ⚡ { $count } 个工作线程
worker-threads-hover = 分配给目录遍历的并行工作窃取式 CPU 核心数量。

# Stats Panel (Bottom)
directories-count = 目录：{ $count }
files-count = 文件：{ $count }
total-size = { $size }
elapsed-time = 时间：{ $time }
scan-speed = 速度：{ $speed }/s

# Selection Info

# Plot Types
plot-size-distribution = 📊 文件大小分布
plot-age-size = 🌌 文件年龄与文件大小
plot-dir-composition = 🍰 目录构成
plot-extension-boxplot = 📦 按扩展名划分的文件大小
plot-temporal-timeline = ⏱ 联动时间线
plot-deduplicator-waste = 👥 按扩展名划分的重复浪费空间

# --- Deduplicator Strings ---
dedup-desc = 使用加密安全的 BLAKE3 哈希，查找并安全移除字节完全相同的文件。
dedup-how-it-works = ℹ 工作原理
dedup-min-size = 最小文件大小：
dedup-ignore-system = 忽略系统文件
dedup-ignore-hidden = 忽略隐藏文件
dedup-start-scan = ⚡ 开始去重扫描
dedup-scan-first = 请先扫描一个目录。
dedup-cancelled-msg = 扫描已取消。请开始新的扫描以查找重复文件。
dedup-analyzing = 正在分析文件…
dedup-no-duplicates = 未找到重复文件组。请尝试降低最小文件大小，或扫描其他文件夹。
no-permission = 无权限
hardlink-badge = 硬链接
dedup-select-items = 🎯 选择项目…
dedup-select-all-but-oldest = 🎯 除最旧以外全部
dedup-select-all-but-newest = 🎯 除最新以外全部
dedup-select-all-but-shortest = 🎯 除路径最短以外全部
dedup-select-all-but-rootmost = 🎯 除最顶层以外全部
dedup-select-all-but-longest = 🎯 除路径最长以外全部
dedup-pref-dir-pattern = 首选目录模式：
dedup-select-all-but-pref = 🎯 除首选目录以外全部
dedup-clear-selection = ❌ 清除选择
dedup-link-menu = 🔗 链接…（{ $count } 个文件）
dedup-link-menu-disabled = 🔗 链接…（0 个文件）
dedup-link-hardlinks = 🔗 将选中项替换为硬链接
dedup-link-softlinks = 🔗 将选中项替换为软链接
dedup-remove-menu = 🗑 移除…（{ $count } 个文件，{ $size }）
dedup-remove-menu-disabled = 🗑 移除…（0 个文件）
dedup-remove-trash = ♻ 将选中项移至回收站
dedup-remove-delete = 🗑 永久删除选中项
dedup-warning-title = ⚠ 数据丢失警告
dedup-warning-desc = { $count ->
   *[other] 将删除 { $count } 个文件的所有版本
}
dedup-warning-no-original = 不会保留任何原始副本：
dedup-warning-details = 你已勾选下列文件的原始副本和所有重复副本。删除它们很可能导致永久性数据丢失：
dedup-cancel-hover = 单击取消扫描
scan-cancel-hover = 单击取消扫描
dedup-current-label = 当前
dedup-phase1-size = 阶段 1/7：正在按大小对所有已扫描文件分组…
dedup-phase1-filter = 阶段 1/7：正在对重复候选文件应用排除筛选…
dedup-phase2-prefix = 阶段 2/7：正在对文件前缀（前 4KB）进行哈希…
dedup-phase3-midpoint = 阶段 3/7：正在对文件中点进行哈希…
dedup-phase4-suffix = 阶段 4/7：正在对文件后缀进行哈希…
dedup-phase5-multirange = 阶段 5/7：正在对大文件进行多区段哈希…
dedup-phase6-full = 阶段 6/7：正在对剩余候选文件进行完整 BLAKE3 哈希…
dedup-phase7-validation = 阶段 7/7：正在进行最终时间戳验证…
dedup-phase-finished = 已完成，用时 { $duration }！找到 { $count } 组重复文件。潜在可回收空间：{ $space }
dedup-scan-cancelled-with-error = 扫描已取消：{ $error }

# Deduplicator Table Headers
dedup-hdr-filename = 文件名
dedup-hdr-directory = 所在目录
dedup-hdr-size = 大小
dedup-hdr-reclaimable = 可回收
dedup-hdr-created = 创建时间
dedup-hdr-modified = 修改时间
dedup-copies-selected = （{ $count ->
   *[other] 已选中 { $count } 个副本
}）

# --- Explorer Details Panel ---
explorer-deselect-hover = 取消选择项目
explorer-selected-items-count = { $count ->
   *[other] 已选中 { $count } 个项目
}
explorer-actions-title = 操作
explorer-actions-operations = 操作：
explorer-action-refresh-hover = 刷新所有选中的目录子树
explorer-grid-type = 类型：
explorer-grid-size = 大小：
explorer-grid-items = 项目数：
explorer-grid-files = 文件数：
explorer-grid-subdirs = 子目录数：
explorer-grid-user = 用户：
explorer-grid-group = 用户组：
explorer-grid-permissions = 权限：
explorer-grid-path = 完整路径：

# Explorer Type Names
type-symlink = 符号链接
type-directory = 目录
type-file = 文件

# Explorer Actions
explorer-action-copy-path = 📋 复制路径
explorer-action-open-file = 📄 打开文件
explorer-action-open-manager = 🗁 打开文件管理器
explorer-action-refresh-subtree = 🔄 刷新子树
explorer-action-move-trash = ♻ 移至回收站
explorer-action-delete-permanently = 🗑 永久删除
explorer-action-refresh-directory = 🔄 刷新目录

# Explorer Empty State
explorer-empty-state = 单击“新建扫描”以浏览磁盘使用情况。
explorer-no-matches = 没有与“{ $query }”匹配的名称。
choose-an-option = 请选择一个选项
load-demo = 👁 加载示例演示快照
placeholder-treemap = 扫描后的文件系统将在此以矩形树图可视化。
placeholder-plots = 扫描后的文件系统将在此绘制图表。

# Treemap Zoom & Navigation
zoom-up = ⏶ 向上
zoom-reset = ❌ 重置
zoom-to-dir = 🔍 在树状图中聚焦
zoom-up-level = ⏶ 向上级目录
zoom-empty-dir = 目录为空

# --- Extensions Panel ---
extensions-header = 扩展名
extensions-empty = 尚未收集到统计数据。
extensions-hover-files = 文件：{ $count }

# --- Operations (Context Actions) ---
op-up-one-level = 向上一级
op-zoom-treemap = 在树状图中聚焦
op-refresh-entire-scan = 刷新整个扫描
op-refresh-directory = 刷新目录
op-scan-folder = 扫描此目录
op-open-file = 打开文件
op-open-file-manager = 在文件管理器中打开
op-open-terminal = 在此处打开终端
op-copy-path = 复制路径
op-copy-name = 复制名称
op-move-trash = 移至回收站
op-permanently-delete = 永久删除
operation-one = 请先仅选择一个项目
operation-at-least-one = 请先选择至少一个项目

# Toast Notifications
toast-already-root = 已位于根目录层级
toast-navigated-up = 已向上移动一级
toast-zoomed-treemap = 已在树状图中聚焦到目录
toast-refreshing-scan = 正在刷新整个扫描…
toast-refreshing-dir = 正在刷新所选目录…
toast-opened-file = 已打开：{ $path }
toast-failed-open-file = 打开文件失败：{ $error }
toast-opened-manager = 已在文件管理器中打开：{ $path }
toast-failed-open-manager = 在文件管理器中打开失败：{ $error }
toast-opened-terminal = 已在以下位置打开终端：{ $path }
toast-failed-open-terminal = 打开终端失败：{ $error }
toast-copied-paths = 已将 { $count ->
   *[other] { $count } 个路径复制到剪贴板
}
toast-copied-names = 已将 { $count ->
   *[other] { $count } 个名称复制到剪贴板
}

# --- Modals ---
modal-remember-confirmation = 记住以后所有文件和目录的确认选择
modal-process-multiple = 你将要处理 { $count } 个文件/项目：
modal-process-single = 你将要处理以下路径：
# Confirm Deletion/Trash/Link Modals
modal-delete-title = ⚠ 永久删除警告
modal-delete-header = ⚠ 永久删除警告！
modal-delete-info = 总大小：{ $size }
modal-delete-warning = 此操作为递归删除。所选路径下的所有文件、文件夹和子目录都将被永久删除且无法恢复（不经过回收站）。
modal-delete-checkbox = 我理解文件将被永久删除且无法恢复。
modal-delete-confirm = 🗑 是，永久删除

modal-trash-title = ♻ 移至回收站
modal-trash-header = ♻ 移至回收站
modal-trash-info = 总大小：{ $size }
modal-trash-warning = 这将把所选路径及其全部内容移至系统回收站，之后可从中恢复或永久删除。
modal-trash-checkbox = 我确认要将其移至回收站。
modal-trash-confirm = ♻ 是，移至回收站

modal-delete-duplicates-title = ⚠ 永久去重警告
modal-delete-duplicates-header = ⚠ 永久删除重复文件警告！
modal-delete-duplicates-info = 可回收空间总计：{ $size }
modal-delete-duplicates-warning = 所有选中的文件都将被永久删除且无法恢复（不经过回收站）。
modal-delete-duplicates-checkbox = 我理解文件将被永久删除且无法恢复。
modal-delete-duplicates-confirm = 🗑 是，永久删除选中项

modal-trash-duplicates-title = ♻ 将重复文件移至回收站
modal-trash-duplicates-header = ♻ 将重复文件移至回收站
modal-trash-duplicates-info = 可回收空间总计：{ $size }
modal-trash-duplicates-warning = 所有选中的文件都将被移至回收站。
modal-trash-duplicates-checkbox = 我确认要将这些文件移至回收站。
modal-trash-duplicates-confirm = ♻ 是，将选中项移至回收站

modal-hardlink-duplicates-title = 🔗 用硬链接替换重复文件
modal-hardlink-duplicates-header = 🔗 用硬链接替换重复文件
modal-hardlink-duplicates-info = 待处理文件总数：{ $count }。累计虚拟大小：{ $size }
modal-hardlink-duplicates-warning = 这将删除选中的重复文件，并将其替换为指向每组中保留的原始文件的文件系统级硬链接。文件在视觉上保持不变，同时释放实际的物理存储空间。
modal-hardlink-duplicates-checkbox = 我确认要将选中的文件替换为硬链接。
modal-hardlink-duplicates-confirm = 🔗 是，替换为硬链接

modal-softlink-duplicates-title = 🔗 用软链接替换重复文件
modal-softlink-duplicates-header = 🔗 用软链接替换重复文件
modal-softlink-duplicates-info = 待处理文件总数：{ $count }。累计虚拟大小：{ $size }
modal-softlink-duplicates-warning = 这将删除选中的重复文件，并将其替换为指向每组中保留的原始文件的文件系统级软链接（符号链接）。文件在视觉上保持不变，同时释放实际的物理存储空间。
modal-softlink-duplicates-checkbox = 我确认要将选中的文件替换为软链接。
modal-softlink-duplicates-confirm = 🔗 是，替换为软链接

# Path Does Not Exist Modal
modal-path-not-exist-title = ❌ 路径不存在！
modal-path-not-exist-msg = 错误：你尝试删除的路径在磁盘上不存在。
modal-close-btn = 关闭
modal-details-label = 详细信息： 
modal-cancel-btn = 取消

# Elevation Recommended Modal
modal-elevation-title = ⚠ 建议提升权限
modal-elevation-desc = eDirStat 默认以标准用户权限运行。但是，Windows 严格限制只有管理员账户才能访问原始物理磁盘句柄。
modal-elevation-mft-disabled = Windows NTFS MFT 驱动程序已禁用
modal-elevation-mft-desc = 没有管理员权限，直接访问磁盘的 MFT 扫描器将无法初始化。文件分析将改用备用的标准遍历驱动程序，扫描性能最多可能降低 20 倍。
modal-elevation-relaunch-prompt = 是否现在以管理员权限重新启动应用程序？
modal-elevation-continue-std = 以标准用户身份继续
modal-elevation-relaunch-btn = 🛡 以管理员身份重新启动

# About Modal
modal-about-title = ℹ 关于 eDirStat
modal-about-author = By: Cody Wyatt Neiman (xangelix) <neiman@cody.to>
modal-about-license-btn = 📜 许可证 (MIT)
modal-about-desc1 = 一款使用 Rust 构建的高性能磁盘空间分析与去重工具包。
modal-about-desc2 = 具备并行工作窃取式目录遍历、采用零解析布局反序列化的压缩快照，以及响应迅速的交互式矩形树图。
modal-about-desc3 = 内置的去重器运行多阶段加密哈希流水线，可安全地隔离重复文件组、计算可回收空间，并正确处理系统级硬链接。
modal-about-licenses-btn = 查看开源许可证
modal-about-version = v{ $version }

# How Deduplication Works Modal
modal-how-dedup-title = ℹ 去重工作原理
modal-how-dedup-desc1 = 本系统并不直接逐字节比较每个文件（那样需要缓慢的两两 O(N²) 扫描），而是采用高度优化的 7 阶段流水线，安全高效地识别相同内容。
modal-how-dedup-pipeline-title = 7 阶段流水线：
modal-how-dedup-why-title = 为什么这样就足够了？
modal-how-dedup-why-desc1 = 这一多阶段筛选确保只有大小、前缀、中点、后缀以及分布式块采样全部相同的文件才会被完整读取。最终通过比较 256-bit BLAKE3 加密哈希，其安全性可与工业级安全传输协议相媲美，从而无需缓慢的两两逐字节比较。

# How Deduplication Works Steps
modal-how-dedup-step1-title = 1. 按大小分组
modal-how-dedup-step1-desc = 文件按其精确字节大小分组。大小唯一的文件会被立即排除，完全无需磁盘 I/O。
modal-how-dedup-step2-title = 2. 前缀哈希
modal-how-dedup-step2-desc = 对剩余候选文件的前 4KB 进行哈希。这可以快速筛除头部或元数据格式不同的文件。
modal-how-dedup-step3-title = 3. 中点哈希
modal-how-dedup-step3-desc = 对剩余文件中部的一个 4KB 块进行哈希，以捕捉内部结构差异。
modal-how-dedup-step4-title = 4. 后缀哈希
modal-how-dedup-step4-desc = 对数据的最后 4KB 进行哈希。这对于识别尾部内容或元数据的差异非常有效。
modal-how-dedup-step5-title = 5. 多区段哈希
modal-how-dedup-step5-desc = 对大文件（超过 100MB）在其整个长度上进行周期性块采样，无需读取整个文件即可验证内容一致性。
modal-how-dedup-step6-title = 6. 完整 BLAKE3 哈希
modal-how-dedup-step6-desc = 对剩余候选文件计算完整的 BLAKE3 加密哈希。由于 256-bit 空间具有极高的抗碰撞性，哈希匹配意味着文件不同的概率微乎其微，无需两两比较即可提供高度可靠的一致性证明。
modal-how-dedup-step7-title = 7. 时间戳验证
modal-how-dedup-step7-desc = 在显示或执行任何去重操作之前，应用程序会验证文件在磁盘上的时间戳，以防自快照生成以来发生的更改。

# Open Source Licenses Modal
modal-licenses-title = 📜 开源许可证
modal-licenses-tab-app = eDirStat (MIT)
modal-licenses-tab-deps = 第三方库
modal-licenses-app-desc = eDirStat 是在 MIT 许可证下发布的开源软件：
modal-licenses-desc = 本应用程序使用了以下第三方库和 crate：
modal-licenses-copy-btn = 📋 复制许可证
modal-licenses-copy-all-btn = 📋 复制许可证

# Processing Modal
modal-processing-title = ⏳ 正在处理…
modal-processing-deletion = 正在删除文件和目录…
modal-processing-trash = 正在将文件和目录移至回收站…
modal-processing-hardlink = 正在用硬链接替换重复文件…
modal-processing-softlink = 正在用软链接替换重复文件…

# Explorer Column Headers
explorer-hdr-name = 名称
explorer-hdr-percentage = 百分比
explorer-hdr-size = 大小
explorer-hdr-items = 项目
explorer-hdr-files = 文件
explorer-hdr-subdirs = 子目录
explorer-hdr-created = 创建时间
explorer-hdr-modified = 修改时间

# Update Checker
update-checking = 正在检查更新…
update-available = 新版本 { $version } 可用！
update-up-to-date = 已是最新版本
update-failed = 更新检查失败：{ $error }

# Themes
theme = 🎨 主题
theme-dark = 深色
theme-high-contrast = 高对比度
theme-light = 浅色
theme-system = 跟随系统

# New Scan Options Modal
modal-scan-options-title = 新建扫描选项
modal-scan-options-header = 开始新的扫描
modal-scan-options-path-label = 要扫描的目录路径：
modal-scan-options-paste-tooltip = 从剪贴板粘贴
modal-scan-options-browse-tooltip = 浏览文件夹…
modal-scan-options-scan-btn = 扫描
modal-scan-options-cancel-btn = 取消
modal-scan-options-same-filesystem = 将扫描限制在同一文件系统/卷内
modal-scan-options-drives-header = 💽 存储驱动器和卷
modal-scan-options-refresh-tooltip = 刷新存储驱动器
modal-scan-options-root-system = 根文件系统
modal-scan-options-selected-badge = ✅ 已选中
modal-scan-options-free-of = { $free } 可用，共 { $total }
modal-scan-options-subtitle = 选择要分析的存储卷、快捷位置或自定义目录。
modal-scan-options-quick-access = 📍 快捷访问
modal-scan-options-path-hint = /要扫描的路径
modal-scan-options-hint = ℹ 请在上方选择驱动器或输入目录路径。
modal-scan-options-sandbox-auth = 🔒 需要沙盒访问权限 — 点击“扫描”以授予访问权限
modal-scan-options-valid-dir = ✅ 有效目录 — 随时可扫描
modal-scan-options-points-to-file = ⚠ 路径指向一个文件 — 请选择文件夹。
modal-scan-options-dir-not-exist = ⚠ 目录在文件系统中不存在。
quick-loc-home = 🏠 用户目录
quick-loc-documents = 📄 文档
quick-loc-downloads = 📥 下载
quick-loc-desktop = 🖥 桌面
quick-loc-pictures = 🖼 图片
search-use-regex = 使用正则表达式 (Regex)
search-match-case = 区分大小写
dedup-pref-dir-hint = 例如 /home/user/Archive

file-menu-close = 关闭扫描
file-menu-quit = 退出

badge-dataless-cloud = 云端 / 无本地数据文件
badge-symlink = 符号链接
badge-special-file = 特殊文件 (管道 / 套接字 / 设备)
badge-permission-denied = 访问被拒绝

# Docker Disk Usage
vis-mode-docker = 📦 Docker
docker-desc = 本地 Docker 的磁盘用量，直接读取磁盘上的数据目录，无需 Docker 进程。
docker-no-install = 此系统上未找到 Docker。
docker-env-roots-title = 数据根目录
docker-env-vmdisks-title = 虚拟磁盘
docker-env-socket = 守护进程套接字：
docker-env-roots-header = 数据根目录（{ $count }）
docker-env-vmdisks-header = 虚拟机磁盘（{ $count }）
docker-kind-overlay2 = overlay2
docker-kind-containerd = containerd (Image 存储)
docker-kind-unknown = 不明布局
docker-kind-overlay = overlay
docker-kind-aufs = aufs
docker-kind-btrfs = btrfs
docker-kind-zfs = zfs
docker-kind-devicemapper = devicemapper
docker-kind-vfs = vfs
docker-kind-windowsfilter = windowsfilter
docker-scope-system = 系统
docker-scope-rootless = 无 root 权限
docker-readable = ✅ 可读
docker-not-readable = ❌ 不可读
docker-vm-size = 显示大小 { $apparent }，磁盘已分配 { $allocated }
docker-vm-note = 💽 Docker Desktop 将所有数据保存在上面的 VM 磁盘内。无法从主系统归其内容。
docker-needs-elevated = ⚠ 找到了 Docker 数据根目录，但无法读取。请以提升的权限 (sudo 或管理员) 运行 eDirStat 以进行分析。
docker-unsupported-layout = 此 Docker 数据根目录使用的存储布局 eDirStat 尚无法分析（目前仅支持 overlay2）。
docker-analyze = ⚡ 分析
docker-analyzing = 正在分析 Docker 数据根目录...
docker-error = Docker 读取失败: { $error }
docker-lbl-images = Image 数据
docker-lbl-shared = 共用层
docker-lbl-unique = 唯一 Image 数据
docker-lbl-containers = 容器 RW
docker-lbl-volumes = 卷
docker-lbl-build-cache = 构建缓存
docker-lbl-logs = 容器记录
docker-lbl-reclaimable = 可回收
docker-section-images = Image
docker-section-containers = 容器
docker-section-volumes = 卷
docker-hdr-id = ID
docker-hdr-shared = 共用
docker-hdr-exclusive = 自用
docker-hdr-layers = 层数
docker-hdr-rw = RW 大小
docker-hdr-log = 记录大小
docker-no-entries = 没有项目。
docker-warnings-title = ⚠ 警告
docker-warn-large-log = 容器 '{ $container }' 的记录文件很大 ({ $size })。
docker-warn-unref-layer = 层 { $cache_id } 未被任何 Image 使用 (可回收 { $size })。
docker-warn-root-unreadable = 数据根目录 { $path } 不可读 (需要提升的权限)。
docker-warn-metadata = 元数据异常: { $detail }
docker-warn-containerd-partial = 正在使用 containerd Image 存储：无法从磁盘确定 Image 和层的归属（计划支持 Docker API），因此本清单仅包含容器、日志、卷和构建缓存。
docker-source-disk = 磁盘扫描
docker-source-partial = 磁盘扫描（部分）
docker-source-api = Docker API
docker-collected-at = 采集时间：{ $time }
docker-refresh = 🔄 刷新
docker-no-snapshot-data = 此快照不包含 Docker 数据。
docker-sandbox-unavailable = App Store 版 eDirStat 不支持直接连接 Docker，但仍可在此查看在其他计算机上采集的快照。
docker-delete = 删除
docker-delete-title = 删除 Docker Image
docker-delete-confirm = 通过 Docker 守护进程删除 Docker Image { $name }（{ $size }）？
docker-delete-warning = 将通过 Docker 守护进程移除该 Image 的标签并删除 Image。此操作无法撤销；仍被其他 Image 引用的层会保留。
docker-delete-force = 强制移除
docker-delete-force-hover = 即使有容器引用也移除 Image（守护进程的 force 标志）。
docker-deleting = 正在删除 Image...
docker-delete-done = 已删除 Image { $name }：移除标签 { $untagged } 个，删除层 { $deleted } 个。
docker-delete-failed = 无法删除 Image：{ $error }
docker-delete-container = 删除容器
docker-delete-volume = 删除卷
docker-delete-container-confirm = 通过 Docker 守护进程删除容器 { $name }（可写层 { $size }，日志 { $extra }）？
docker-delete-volume-confirm = 通过 Docker 守护进程删除卷 { $name }（{ $size }）？
docker-delete-container-warning = 将通过 Docker 守护进程永久移除该容器。此操作无法撤销。
docker-delete-volume-warning = 将通过 Docker 守护进程永久移除该卷及其数据。此操作无法撤销。
docker-delete-container-force-hover = 即使容器仍在运行也将其移除（守护进程的 force 标志）。
docker-delete-volume-force-hover = 即使有容器正在使用也移除该卷（守护进程的 force 标志）。
docker-deleting-container = 正在删除容器...
docker-deleting-volume = 正在删除卷...
docker-delete-container-done = 已删除容器 { $name }。
docker-delete-volume-done = 已删除卷 { $name }。
docker-delete-container-failed = 无法删除容器：{ $error }
docker-delete-volume-failed = 无法删除卷：{ $error }
docker-hdr-created = 创建时间
docker-hdr-refs = 引用数
docker-delete-title-multi = 删除 Docker Image
docker-delete-container-multi = 删除容器
docker-delete-volume-multi = 删除卷
docker-delete-confirm-multi = 通过 Docker 守护进程删除 { $count } 个 Image（共 { $size }）？
docker-delete-container-confirm-multi = 通过 Docker 守护进程删除 { $count } 个容器（共：可写层 { $size }，日志 { $extra }）？
docker-delete-volume-confirm-multi = 通过 Docker 守护进程删除 { $count } 个卷（共 { $size }）？
docker-delete-more = ... 以及另外 { $count } 个
docker-delete-done-multi = 已删除 { $count } 个 Image：移除标签 { $untagged } 个，删除层 { $deleted } 个。
docker-delete-container-done-multi = 已删除 { $count } 个容器。
docker-delete-volume-done-multi = 已删除 { $count } 个卷。
docker-delete-partial-multi = { $count } 个中已删除 { $succeeded } 个，{ $failed } 个失败。首个错误：{ $error }
badge-docker = Docker 数据根目录
badge-docker-vm = Docker 虚拟磁盘
badge-docker-area = Docker { $area } 存储

# Cleanup
vis-mode-cleanup = 🧹 清理
cleanup-desc = 本次扫描中可回收空间的常见目录：可移至回收站的构建产物和缓存，以及最好用自带工具清理的系统缓存。
cleanup-summary = { $count } 个位置可释放 { $size }
cleanup-regenerable-total = { $size } 可直接回收
cleanup-tool-total = { $size } 建议用系统工具清理
cleanup-tier-regenerable = 可重新生成
cleanup-tier-tool = 系统工具
cleanup-empty = 本次扫描中没有已知的清理目标。
cleanup-analyzing = 正在扫描结果中查找清理目标...
cleanup-run-command = 在终端中运行：
cleanup-copy = 复制
cleanup-copied = 命令已复制到剪贴板。
cleanup-age-days = { $days } 天
cleanup-age-fresh = 最近
cleanup-toast = 🗑 发现 { $size } 可回收空间，打开“清理”标签页查看。
cleanup-hdr-tier = 类别
cleanup-hdr-title = 内容
cleanup-hdr-path = 位置
cleanup-hdr-age = 时长
cleanup-hdr-action = 操作

# Messages, plots, and what the cleanup tab finds
toast-snapshot-loaded = 已加载快照：{ $name }
toast-snapshot-saved = 已保存快照：{ $name }
toast-snapshot-load-failed = 无法加载快照：{ $error }
toast-snapshot-save-failed = 无法保存快照：{ $error }
toast-trashed = 已移至回收站：{ $count }
toast-trash-failed = 无法移至回收站：{ $count }
toast-deleted = 已永久删除：{ $count }
toast-delete-failed = 无法删除：{ $count }
toast-hardlinked = 已替换为硬链接：{ $count }
toast-softlinked = 已替换为软链接：{ $count }
toast-link-failed = 无法替换为链接：{ $count }
toast-permission-denied = 权限不足：{ $count }。请尝试以更高权限运行。
file-dialog-all = 所有文件
file-dialog-compressed = 压缩快照
file-dialog-plain = 未压缩快照
modal-about-privacy = 隐私政策
extensions-none = （无扩展名）
plot-no-files = 没有可绘制的文件数据。
plot-folder-empty = 所选文件夹中没有可绘制的内容。
plot-folder = 文件夹：{ $name }
plot-other = 其他
plot-axis-children = 文件夹内容
plot-axis-cumulative = 累计大小
plot-waste-no-scan = 尚无重复文件数据。请先在重复文件查找器中运行扫描。
plot-waste-none = 这里没有浪费空间的重复文件。
plot-waste-total = 浪费空间总计：
plot-axis-extension = 文件扩展名
plot-axis-wasted = 浪费的空间
plot-box-too-few = 没有扩展名拥有足够的文件来绘制箱线图。
plot-axis-top-extensions = 最常见的扩展名
plot-axis-size = 文件大小
plot-axis-size-range = 文件大小范围
plot-axis-count = 文件数量
plot-axis-age = 距上次更改的天数
plot-axis-space = 磁盘空间
plot-axis-modified = 已修改的文件
plot-time-empty = 没有可绘制的修改时间。
plot-time-hint = 两条时间线会一起缩放和滚动。
plot-top-files = 最大的 5,000 个文件
cleanup-what-cache = { $name } 缓存
cleanup-what-rust = Rust 构建文件
cleanup-what-node = Node.js 软件包
cleanup-what-venv = Python 虚拟环境
cleanup-what-thumbnails = 缩略图
cleanup-what-journal = systemd 日志
cleanup-hint-command = 可用 `{ $command }` 恢复。
cleanup-hint-download = 需要时会重新下载。
cleanup-hint-rebuild = 需要时会重新创建。
cleanup-hint-venv = 可根据项目依赖重新创建。
cleanup-hint-packages = 移除不再安装的软件包。
cleanup-hint-journal = 保留最近的 100 MB。

# --- The bars around the explorer and the treemap ---
filter-hint = 筛选文件和文件夹
color-by = 着色依据
color-by-type = 类型
color-by-age = 时间
color-by-folder = 文件夹
extensions-other = 其他全部
details-bytes = { $count } 字节
details-share = 占本次扫描的 { $share }
status-selected = 已选择 { $size }
age-month = 不到 1 个月
age-half-year = 1–6 个月
age-year = 6–12 个月
age-two-years = 1–2 年
age-older = 2 年以上
age-unknown = 无日期
