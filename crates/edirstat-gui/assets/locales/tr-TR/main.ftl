# Menu Bar Dropdowns
file = Dosya
view = Görünüm
help = Yardım

# Menu Bar Actions
new-scan = 🔍 Yeni tarama
save-snapshot = 💾 Anlık görüntüyü kaydet
load-snapshot = 📂 Anlık görüntü yükle

# Menu Bar Status
idle = Boşta

# View Menu Options
monospace-paths = 🅰 Eş aralıklı yollar
highlight-duplicates = ✨ Yinelenenleri vurgula
treemap-borders = 🔳 Treemap kenarlıkları
treemap-style =  Treemap stili
treemap-classic = Klasik
treemap-style-flat = Düz
treemap-style-vertical = Dikey geçiş
treemap-style-offset-vertical = Kaydırılmış dikey geçiş
treemap-style-diagonal = Çapraz geçiş
treemap-style-cushion = Yastık gölgelendirmesi
deletion-confirmation = 🗑 Silme onayı
trash-confirmation = ♻ Çöp kutusu onayı
time-format = 🕒 Saat biçimi
size-metric = 💽 Boyutlar
size-on-disk = Diskteki boyut
size-logical = Mantıksal boyut
language = 💬 Dil
layout-mode = Yerleşim modu:
classic-layout = Klasik yerleşim
windirstat-layout = WinDirStat yerleşimi
vis-mode-treemap = 🔲 Treemap
vis-mode-plots = 📊 Grafikler
select-plot-label = Grafik seç:
vis-mode-deduplicator = 👥 Yinelenen dosya bulucu

# Panel Toggles
toggle-left-panel = { $collapsed ->
    [true] ▶ Sol paneli göster
   *[false] ◀ Sol paneli gizle
}

toggle-right-panel = { $collapsed ->
    [true] { $is_classic ->
        [true] ◀ Sağ paneli göster
       *[false] ▶ Uzantılar panelini göster
    }
   *[false] { $is_classic ->
        [true] ▶ Sağ paneli gizle
       *[false] ◀ Uzantılar panelini gizle
    }
}

collapse-all = ⏏ Tümünü daralt
about = ℹ Hakkında
web-not-available = Bu özellik web sürümünde kullanılamaz

# Status Indicators
scanning-disk = Disk taranıyor...
scan-complete = ✓ Tarama tamamlandı
scan-cancelled = Tarama iptal edildi
worker-threads = ⚡ { $count } çalışma iş parçacığı
worker-threads-hover = Dizin taraması için ayrılan paralel, iş çalan CPU çekirdeği sayısı.

# Stats Panel (Bottom)
directories-count = Dizinler: { $count }
files-count = Dosyalar: { $count }
total-size = { $size }
elapsed-time = Süre: { $time }
scan-speed = Hız: { $speed }/sn

# Selection Info

# Plot Types
plot-size-distribution = 📊 Dosya boyutu dağılımı
plot-age-size = 🌌 Dosya yaşı ve boyutu
plot-dir-composition = 🍰 Dizin bileşimi
plot-extension-boxplot = 📦 Uzantıya göre dosya boyutları
plot-temporal-timeline = ⏱ Bağlantılı zaman çizelgeleri
plot-deduplicator-waste = 👥 Uzantıya göre yinelenen alan kaybı

# --- Deduplicator Strings ---
dedup-desc = Kriptografik olarak güvenli BLAKE3 özetleriyle birebir aynı dosyaları bulun ve güvenle kaldırın.
dedup-how-it-works = ℹ Nasıl çalışır
dedup-min-size = En küçük dosya boyutu:
dedup-ignore-system = Sistem dosyalarını yoksay
dedup-ignore-hidden = Gizli dosyaları yoksay
dedup-start-scan = ⚡ Yinelenen taramasını başlat
dedup-scan-first = Önce bir dizin tarayın.
dedup-cancelled-msg = Tarama iptal edildi. Yinelenenleri bulmak için yeni bir tarama başlatın.
dedup-analyzing = Dosyalar analiz ediliyor...
dedup-no-duplicates = Yinelenen grup bulunamadı. En küçük dosya boyutunu azaltmayı veya farklı bir klasör taramayı deneyin.
no-permission = İzin yok
hardlink-badge = Sabit bağlantı
dedup-select-items = 🎯 Öğeleri seç...
dedup-select-all-but-oldest = 🎯 En eski hariç tümü
dedup-select-all-but-newest = 🎯 En yeni hariç tümü
dedup-select-all-but-shortest = 🎯 En kısa yol hariç tümü
dedup-select-all-but-rootmost = 🎯 Kök dizine en yakın hariç tümü
dedup-select-all-but-longest = 🎯 En uzun yol hariç tümü
dedup-pref-dir-pattern = Tercih edilen dizin deseni:
dedup-select-all-but-pref = 🎯 Tercih edilen dizin hariç tümü
dedup-clear-selection = ❌ Seçimi temizle
dedup-link-menu = 🔗 Bağla... ({ $count } dosya)
dedup-link-menu-disabled = 🔗 Bağla... (0 dosya)
dedup-link-hardlinks = 🔗 Seçilenleri sabit bağlantılarla değiştir
dedup-link-softlinks = 🔗 Seçilenleri sembolik bağlantılarla değiştir
dedup-remove-menu = 🗑 Kaldır... ({ $count } dosya, { $size })
dedup-remove-menu-disabled = 🗑 Kaldır... (0 dosya)
dedup-remove-trash = ♻ Seçilenleri çöp kutusuna taşı
dedup-remove-delete = 🗑 Seçilenleri kalıcı olarak sil
dedup-warning-title = ⚠ VERİ KAYBI UYARISI
dedup-warning-desc = { $count ->
   *[other] { $count } dosyanın tüm kopyaları siliniyor
}
dedup-warning-no-original = Özgün kopya kalmayacak:
dedup-warning-details = Aşağıdaki dosyaların özgün ve yinelenen tüm kopyalarını seçtiniz. Silme işlemi kalıcı veri kaybına yol açabilir:
dedup-cancel-hover = Taramayı iptal etmek için tıklayın
scan-cancel-hover = Taramayı iptal etmek için tıklayın
dedup-current-label = Geçerli
dedup-phase1-size = Aşama 1/7: Taranan tüm dosyalar boyuta göre gruplanıyor...
dedup-phase1-filter = Aşama 1/7: Yinelenen adaylarından hariç tutulanlar ayıklanıyor...
dedup-phase2-prefix = Aşama 2/7: Dosya başlangıçları özetleniyor (ilk 4 KB)...
dedup-phase3-midpoint = Aşama 3/7: Dosya orta noktaları özetleniyor...
dedup-phase4-suffix = Aşama 4/7: Dosya sonları özetleniyor...
dedup-phase5-multirange = Aşama 5/7: Büyük dosyalarda çok aralıklı özetleme yapılıyor...
dedup-phase6-full = Aşama 6/7: Kalan adaylar için tam BLAKE3 özeti hesaplanıyor...
dedup-phase7-validation = Aşama 7/7: Son zaman damgası doğrulaması yapılıyor...
dedup-phase-finished = { $duration } içinde tamamlandı. { $count } yinelenen grup bulundu. Geri kazanılabilir alan: { $space }
dedup-scan-cancelled-with-error = Tarama iptal edildi: { $error }

# Deduplicator Table Headers
dedup-hdr-filename = Dosya adı
dedup-hdr-directory = Üst dizin
dedup-hdr-size = Boyut
dedup-hdr-reclaimable = Geri kazanılabilir
dedup-hdr-created = Oluşturulma
dedup-hdr-modified = Değiştirilme
dedup-copies-selected = ({ $count ->
   *[other] { $count } kopya seçildi
})

# --- Explorer Details Panel ---
explorer-deselect-hover = Öğelerin seçimini kaldır
explorer-selected-items-count = { $count ->
   *[other] { $count } öğe seçildi
}
explorer-actions-title = İşlemler
explorer-actions-operations = İşlemler:
explorer-action-refresh-hover = Seçili tüm dizin alt ağaçlarını yenile
explorer-grid-type = Tür:
explorer-grid-size = Boyut:
explorer-grid-items = Öğeler:
explorer-grid-files = Dosyalar:
explorer-grid-subdirs = Alt dizinler:
explorer-grid-user = Kullanıcı:
explorer-grid-group = Grup:
explorer-grid-permissions = İzinler:
explorer-grid-path = Tam yol:

# Explorer Type Names
type-symlink = Sembolik bağlantı
type-directory = Dizin
type-file = Dosya

# Explorer Actions
explorer-action-copy-path = 📋 Yolu kopyala
explorer-action-open-file = 📄 Dosyayı aç
explorer-action-open-manager = 🗁 Dosya yöneticisinde aç
explorer-action-refresh-subtree = 🔄 Alt ağacı yenile
explorer-action-move-trash = ♻ Çöp kutusuna taşı
explorer-action-delete-permanently = 🗑 Kalıcı olarak sil
explorer-action-refresh-directory = 🔄 Dizini yenile

# Explorer Empty State
explorer-empty-state = Disk kullanımını incelemek için “Yeni tarama”yı seçin.
explorer-no-matches = “{ $query }” ile eşleşen ad yok.
choose-an-option = Bir seçenek belirleyin
load-demo = 👁 Örnek anlık görüntüyü yükle
placeholder-treemap = Taranan dosya sistemi burada treemap olarak görüntülenecek.
placeholder-plots = Taranan dosya sistemi burada grafik olarak görüntülenecek.

# Treemap Zoom & Navigation
zoom-up = ⏶ Yukarı
zoom-reset = ❌ Sıfırla
zoom-to-dir = 🔍 Treemap'te Odaklan
zoom-up-level = ⏶ Bir Düzey Yukarı
zoom-empty-dir = Dizin boş

# --- Extensions Panel ---
extensions-header = Uzantılar
extensions-empty = Henüz istatistik toplanmadı.
extensions-hover-files = Dosyalar: { $count }

# --- Operations (Context Actions) ---
op-up-one-level = Bir üst düzeye çık
op-zoom-treemap = Treemap'te Odaklan
op-refresh-entire-scan = Tüm taramayı yenile
op-refresh-directory = Dizini yenile
op-scan-folder = Bu dizini tara
op-open-file = Dosyayı aç
op-open-file-manager = Dosya yöneticisinde aç
op-open-terminal = Burada terminal aç
op-copy-path = Yolu kopyala
op-copy-name = Adı kopyala
op-move-trash = Çöp kutusuna taşı
op-permanently-delete = Kalıcı olarak sil
operation-one = Önce yalnızca bir öğe seçin
operation-at-least-one = Önce en az bir öğe seçin

# Toast Notifications
toast-already-root = Zaten kök düzeydesiniz
toast-navigated-up = Bir üst düzeye çıkıldı
toast-zoomed-treemap = Treemap dizine odaklandı
toast-refreshing-scan = Tüm tarama yenileniyor...
toast-refreshing-dir = Seçili dizin veya dizinler yenileniyor...
toast-opened-file = Açıldı: { $path }
toast-failed-open-file = Dosya açılamadı: { $error }
toast-opened-manager = Dosya yöneticisinde açıldı: { $path }
toast-failed-open-manager = Dosya yöneticisi açılamadı: { $error }
toast-opened-terminal = Terminal açıldı: { $path }
toast-failed-open-terminal = Terminal açılamadı: { $error }
toast-copied-paths = { $count ->
   *[other] { $count } yol panoya kopyalandı
}
toast-copied-names = { $count ->
   *[other] { $count } ad panoya kopyalandı
}

# --- Modals ---
modal-remember-confirmation = Tüm sonraki dosya ve dizinler için onayı hatırla
modal-process-multiple = { $count } dosya/öğe üzerinde işlem yapmak üzeresiniz:
modal-process-single = Aşağıdaki yol üzerinde işlem yapmak üzeresiniz:

# Confirm Deletion/Trash/Link Modals
modal-delete-title = ⚠ KALICI SİLME UYARISI
modal-delete-header = ⚠ Kalıcı silme uyarısı!
modal-delete-info = Toplam boyut: { $size }
modal-delete-warning = Bu işlem özyinelemeli silmedir. Seçili yol veya yolların altındaki tüm dosyalar, klasörler ve alt dizinler geri dönüşüm kutusu atlanarak kalıcı biçimde silinecek ve geri getirilemeyecektir.
modal-delete-checkbox = Dosyaların kalıcı olarak silineceğini ve geri getirilemeyeceğini anlıyorum.
modal-delete-confirm = 🗑 Evet, kalıcı olarak sil

modal-trash-title = ♻ ÇÖP KUTUSUNA TAŞI
modal-trash-header = ♻ Çöp kutusuna taşı
modal-trash-info = Toplam boyut: { $size }
modal-trash-warning = Seçili yol veya yollar ve tüm içerikleri, daha sonra geri yüklenebilecek ya da kalıcı olarak silinebilecek sistem geri dönüşüm kutusuna taşınacak.
modal-trash-checkbox = Bunu çöp kutusuna taşımak istediğimi onaylıyorum.
modal-trash-confirm = ♻ Evet, çöp kutusuna taşı

modal-delete-duplicates-title = ⚠ KALICI YİNELENEN SİLME UYARISI
modal-delete-duplicates-header = ⚠ Kalıcı yinelenen silme uyarısı!
modal-delete-duplicates-info = Geri kazanılacak toplam alan: { $size }
modal-delete-duplicates-warning = Seçili tüm dosyalar geri dönüşüm kutusu atlanarak kalıcı biçimde silinecek ve geri getirilemeyecektir.
modal-delete-duplicates-checkbox = Dosyaların kalıcı olarak silineceğini ve geri getirilemeyeceğini anlıyorum.
modal-delete-duplicates-confirm = 🗑 Evet, seçilenleri kalıcı olarak sil

modal-trash-duplicates-title = ♻ YİNELENENLERİ ÇÖP KUTUSUNA TAŞI
modal-trash-duplicates-header = ♻ Yinelenenleri çöp kutusuna taşı
modal-trash-duplicates-info = Geri kazanılacak toplam alan: { $size }
modal-trash-duplicates-warning = Seçili tüm dosyalar geri dönüşüm kutusuna taşınacak.
modal-trash-duplicates-checkbox = Bunları çöp kutusuna taşımak istediğimi onaylıyorum.
modal-trash-duplicates-confirm = ♻ Evet, seçilenleri çöp kutusuna taşı

modal-hardlink-duplicates-title = 🔗 YİNELENENLERİ SABİT BAĞLANTILARLA DEĞİŞTİR
modal-hardlink-duplicates-header = 🔗 Yinelenenleri sabit bağlantılarla değiştir
modal-hardlink-duplicates-info = İşlem yapılacak toplam dosya: { $count }. Toplam sanal boyut: { $size }
modal-hardlink-duplicates-warning = Bu işlem seçili yinelenen dosyaları siler ve her grupta kalan özgün dosyayı işaret eden dosya sistemi düzeyindeki sabit bağlantılarla değiştirir. Dosyalar görünür kalırken kullanılan fiziksel alan azalır.
modal-hardlink-duplicates-checkbox = Seçili dosyaları sabit bağlantılarla değiştirmek istediğimi onaylıyorum.
modal-hardlink-duplicates-confirm = 🔗 Evet, sabit bağlantılarla değiştir

modal-softlink-duplicates-title = 🔗 YİNELENENLERİ SEMBOLİK BAĞLANTILARLA DEĞİŞTİR
modal-softlink-duplicates-header = 🔗 Yinelenenleri sembolik bağlantılarla değiştir
modal-softlink-duplicates-info = İşlem yapılacak toplam dosya: { $count }. Toplam sanal boyut: { $size }
modal-softlink-duplicates-warning = Bu işlem seçili yinelenen dosyaları siler ve her grupta kalan özgün dosyayı işaret eden dosya sistemi düzeyindeki sembolik bağlantılarla değiştirir. Dosyalar görünür kalırken kullanılan fiziksel alan azalır.
modal-softlink-duplicates-checkbox = Seçili dosyaları sembolik bağlantılarla değiştirmek istediğimi onaylıyorum.
modal-softlink-duplicates-confirm = 🔗 Evet, sembolik bağlantılarla değiştir

# Path Does Not Exist Modal
modal-path-not-exist-title = ❌ Yol mevcut değil!
modal-path-not-exist-msg = Hata: Silmeye çalıştığınız yol diskte bulunmuyor.
modal-close-btn = Kapat
modal-details-label = Ayrıntılar:
modal-cancel-btn = İptal

# Elevation Recommended Modal
modal-elevation-title = ⚠ Yönetici yetkisi önerilir
modal-elevation-desc = eDirStat varsayılan olarak standart kullanıcı izinleriyle çalışır. Ancak Windows, fiziksel diske ham erişimi yönetici hesaplarıyla sınırlar.
modal-elevation-mft-disabled = Windows NTFS MFT sürücüsü devre dışı
modal-elevation-mft-desc = Yönetici yetkisi olmadan, diske doğrudan erişen MFT tarayıcısı başlatılamaz. Dosya analizi standart tarama sürücüsünü kullanır; bu da tarama performansını 20 kata kadar azaltabilir.
modal-elevation-relaunch-prompt = Uygulamayı şimdi yönetici yetkileriyle yeniden başlatmak ister misiniz?
modal-elevation-continue-std = Standart kullanıcı olarak devam et
modal-elevation-relaunch-btn = 🛡 Yönetici olarak yeniden başlat

# About Modal
modal-about-title = ℹ eDirStat hakkında
modal-about-author = Geliştiren: Cody Wyatt Neiman (xangelix) <neiman@cody.to>
modal-about-license-btn = 📜 Lisans (MIT)
modal-about-desc1 = Rust ile geliştirilmiş yüksek performanslı disk alanı analiz ve yinelenen bulma aracı.
modal-about-desc2 = Paralel iş çalan dizin taraması, sıkıştırılmış anlık görüntüler, sıfır ayrıştırmalı yerleşim geri yükleme ve duyarlı etkileşimli treemap özelliklerini sunar.
modal-about-desc3 = Yerleşik yinelenen bulucu, özdeş dosya gruplarını güvenle ayırmak, geri kazanılabilir alanı hesaplamak ve sistem düzeyi sabit bağlantıları korumak için çok aşamalı kriptografik özetleme hattı kullanır.
modal-about-licenses-btn = Açık kaynak lisanslarını görüntüle
modal-about-version = v{ $version }

# How Deduplication Works Modal
modal-how-dedup-title = ℹ Yinelenen bulucu nasıl çalışır
modal-how-dedup-desc1 = Bu sistem, her dosyanın baytlarını yavaş ve ikili O(N²) karşılaştırmalarla okumak yerine, aynı içeriği güvenli ve verimli biçimde tanımlamak için yüksek düzeyde optimize edilmiş 7 aşamalı bir hat kullanır.
modal-how-dedup-pipeline-title = 7 aşamalı süreç:
modal-how-dedup-why-title = Bu neden yeterli?
modal-how-dedup-why-desc1 = Çok aşamalı filtre; yalnızca boyutu, başlangıcı, orta noktası, sonu ve dağıtılmış blok örnekleri aynı olan dosyaların tamamının okunmasını sağlar. Son aşamada 256 bit BLAKE3 kriptografik özeti karşılaştırılır; bu da yavaş ikili bayt karşılaştırmalarına gerek kalmadan çok güçlü bir özdeşlik kanıtı sunar.

# How Deduplication Works Steps
modal-how-dedup-step1-title = 1. Boyuta göre ayırma
modal-how-dedup-step1-desc = Dosyalar bayt cinsinden kesin boyutlarına göre gruplanır. Eşsiz boyuta sahip dosyalar, disk G/Ç işlemi yapılmadan hemen elenir.
modal-how-dedup-step2-title = 2. Başlangıç özeti
modal-how-dedup-step2-desc = Kalan adayların ilk 4 KB bölümü özetlenir. Bu işlem, başlığı veya meta veri biçimi farklı dosyaları hızla eler.
modal-how-dedup-step3-title = 3. Orta nokta özeti
modal-how-dedup-step3-desc = Kalan dosyaların merkezinden alınan 4 KB blok özetlenir; böylece iç yapısal farklılıklar yakalanır.
modal-how-dedup-step4-title = 4. Son bölüm özeti
modal-how-dedup-step4-desc = Verinin son 4 KB bölümü özetlenir. Bu yöntem, sondaki içerik veya meta veri farklarını belirlemede etkilidir.
modal-how-dedup-step5-title = 5. Çok aralıklı özetleme
modal-how-dedup-step5-desc = Büyük dosyalarda (100 MB üzeri), tüm dosyayı okumadan içerik tutarlılığını doğrulamak için dosya boyunca düzenli blok örnekleri alınır.
modal-how-dedup-step6-title = 6. Tam BLAKE3 özeti
modal-how-dedup-step6-desc = Kalan adaylar için tam BLAKE3 kriptografik özeti hesaplanır. 256 bitlik alanın yüksek çakışma direnci sayesinde eşleşen özetler, dosyaların farklı olma olasılığını ihmal edilebilir düzeye indirir.
modal-how-dedup-step7-title = 7. Zaman damgası doğrulaması
modal-how-dedup-step7-desc = Herhangi bir yinelenen işlemi gösterilmeden veya yürütülmeden hemen önce, taramadan sonra oluşmuş değişikliklere karşı dosyaların disk üzerindeki zaman damgaları doğrulanır.

# Open Source Licenses Modal
modal-licenses-title = 📜 Açık kaynak lisansları
modal-licenses-tab-app = eDirStat (MIT)
modal-licenses-tab-deps = Üçüncü taraf kütüphaneler
modal-licenses-app-desc = eDirStat, MIT Lisansı altında dağıtılan açık kaynaklı bir yazılımdır:
modal-licenses-desc = Bu uygulamada aşağıdaki üçüncü taraf kütüphaneler ve Rust paketleri kullanılmaktadır:
modal-licenses-copy-btn = 📋 Lisansı kopyala
modal-licenses-copy-all-btn = 📋 Lisansları kopyala

# Processing Modal
modal-processing-title = ⏳ İşleniyor...
modal-processing-deletion = Dosyalar ve dizinler siliniyor...
modal-processing-trash = Dosyalar ve dizinler çöp kutusuna taşınıyor...
modal-processing-hardlink = Yinelenenler sabit bağlantılarla değiştiriliyor...
modal-processing-softlink = Yinelenenler sembolik bağlantılarla değiştiriliyor...

# Explorer Column Headers
explorer-hdr-name = Ad
explorer-hdr-percentage = Yüzde
explorer-hdr-size = Boyut
explorer-hdr-items = Öğeler
explorer-hdr-files = Dosyalar
explorer-hdr-subdirs = Alt dizinler
explorer-hdr-created = Oluşturulma
explorer-hdr-modified = Değiştirilme

# Update Checker
update-checking = Güncellemeler denetleniyor...
update-available = Yeni sürüm { $version } kullanılabilir!
update-up-to-date = Güncelsiniz
update-failed = Güncelleme denetimi başarısız oldu: { $error }

# Themes
theme = 🎨 Tema
theme-dark = Koyu
theme-high-contrast = Yüksek kontrast
theme-light = Açık
theme-system = Sistem

# New Scan Options Modal
modal-scan-options-title = Yeni tarama seçenekleri
modal-scan-options-header = Yeni tarama başlat
modal-scan-options-path-label = Taranacak dizin yolu:
modal-scan-options-paste-tooltip = Panodan yapıştır
modal-scan-options-browse-tooltip = Klasöre göz at...
modal-scan-options-scan-btn = Tara
modal-scan-options-cancel-btn = İptal
modal-scan-options-same-filesystem = Taramayı aynı dosya sistemi/birimle sınırla
modal-scan-options-drives-header = 💽 Depolama sürücüleri ve birimler
modal-scan-options-refresh-tooltip = Depolama sürücülerini yenile
modal-scan-options-root-system = Kök sistem
modal-scan-options-selected-badge = ✅ Seçili
modal-scan-options-free-of = { $total } alanın { $free } kadarı boş
modal-scan-options-subtitle = Analiz etmek için bir depolama birimi, hızlı konum veya özel dizin seçin.
modal-scan-options-quick-access = 📍 Hızlı Erişim Kısayolları
modal-scan-options-path-hint = /taranacak/dizin
modal-scan-options-hint = ℹ Yukarıdan bir sürücü seçin veya bir dizin yolu girin.
modal-scan-options-sandbox-auth = 🔒 Korumalı Alan Erişimi Gerekli — Erişim İzni Vermek İçin Tara'ya Tıklayın
modal-scan-options-valid-dir = ✅ Geçerli Dizin — Taramaya Hazır
modal-scan-options-points-to-file = ⚠ Yol bir dosyayı gösteriyor — lütfen bir klasör seçin.
modal-scan-options-dir-not-exist = ⚠ Dizin dosya sisteminde mevcut değil.
quick-loc-home = 🏠 Ev Dizini
quick-loc-documents = 📄 Belgeler
quick-loc-downloads = 📥 İndirilenler
quick-loc-desktop = 🖥 Masaüstü
quick-loc-pictures = 🖼 Resimler
search-use-regex = Düzenli İfade Kullan (Regex)
search-match-case = Büyük/Küçük Harfe Duyarlı
dedup-pref-dir-hint = örn. /home/user/Archive

file-menu-close = Taramayı Kapat
file-menu-quit = Çıkış

badge-dataless-cloud = Bulut / Verisiz Dosya
badge-symlink = Sembolik Bağlantı
badge-special-file = Özel Dosya (Kanal / Soket / Aygıt)
badge-permission-denied = Erişim Engellendi

# Docker Disk Usage
vis-mode-docker = 📦 Docker
docker-desc = Yerel Docker kurulumunun disk kullanımı, diskteki veri dizininden doğrudan okunur — daemon bağlantısı gerekmez.
docker-no-install = Bu makinede Docker kurulumu algılanamadı.
docker-env-roots-title = Veri Dizinleri
docker-env-vmdisks-title = Sanal Makine Diskleri
docker-env-socket = Daemon soketi:
docker-env-roots-header = Veri kökleri ({ $count })
docker-env-vmdisks-header = Sanal makine diskleri ({ $count })
docker-kind-overlay2 = overlay2
docker-kind-containerd = containerd (imaj deposu)
docker-kind-unknown = bilinmeyen düzen
docker-kind-overlay = overlay
docker-kind-aufs = aufs
docker-kind-btrfs = btrfs
docker-kind-zfs = zfs
docker-kind-devicemapper = devicemapper
docker-kind-vfs = vfs
docker-kind-windowsfilter = windowsfilter
docker-scope-system = sistem
docker-scope-rootless = rootless
docker-readable = ✅ okunabilir
docker-not-readable = ❌ okunamaz
docker-vm-size = { $apparent } görünen, diskte { $allocated } ayrılmış
docker-vm-note = 💽 Docker Desktop tüm verilerini yukarıdaki VM diskinin içinde saklar; içerik ana makineden atanamaz.
docker-needs-elevated = ⚠ Bir Docker veri dizini bulundu ancak okunamıyor. Analiz etmek için eDirStat'ı yükseltilmiş ayrıcalıklarla (sudo veya yönetici) çalıştırın.
docker-unsupported-layout = Bu Docker veri kökü, eDirStat'ın henüz analiz edemediği bir depolama düzeni kullanıyor (şimdilik yalnızca overlay2).
docker-analyze = ⚡ Analiz Et
docker-analyzing = Docker veri dizini analiz ediliyor...
docker-error = Docker envanteri başarısız: { $error }
docker-lbl-images = İmaj Verileri
docker-lbl-shared = Paylaşılan Katmanlar
docker-lbl-unique = Benzersiz İmaj Verileri
docker-lbl-containers = Konteyner RW
docker-lbl-volumes = Birimler
docker-lbl-build-cache = Build Cache
docker-lbl-logs = Konteyner Günlükleri
docker-lbl-reclaimable = Geri Kazanılabilir
docker-section-images = İmajlar
docker-section-containers = Konteynerler
docker-section-volumes = Birimler
docker-hdr-id = ID
docker-hdr-shared = Paylaşılan
docker-hdr-exclusive = Özel
docker-hdr-layers = Katmanlar
docker-hdr-rw = RW Boyutu
docker-hdr-log = Günlük Boyutu
docker-no-entries = Girdi yok.
docker-warnings-title = ⚠ Uyarılar
docker-warn-large-log = '{ $container }' konteynerinin büyük bir günlük dosyası var ({ $size }).
docker-warn-unref-layer = { $cache_id } katmanı hiçbir imaj tarafından kullanılmıyor ({ $size } geri kazanılabilir).
docker-warn-root-unreadable = { $path } veri dizini okunamıyor (yükseltilmiş ayrıcalıklar gerekli).
docker-warn-metadata = Üst veri sorunu: { $detail }
docker-warn-containerd-partial = containerd imaj deposu kullanımda: imajlar ve katmanlar diskten ilişkilendirilemez (Docker API desteği planlanıyor); bu envanter yalnızca konteynerleri, günlükleri, birimleri ve derleme önbelleğini kapsar.
docker-source-disk = disk taraması
docker-source-partial = disk taraması (kısmi)
docker-source-api = Docker API
docker-collected-at = { $time } tarihinde toplandı
docker-refresh = 🔄 Yenile
docker-no-snapshot-data = Bu anlık görüntüde Docker verisi yok.
docker-sandbox-unavailable = Canlı Docker entegrasyonu, eDirStat'ın App Store sürümünde kullanılamaz; ancak diğer makinelerde toplanan anlık görüntüler burada yine de incelenebilir.
docker-delete = Sil
docker-delete-title = Docker imajını sil
docker-delete-confirm = { $name } ({ $size }) Docker imajı, Docker daemon üzerinden silinsin mi?
docker-delete-warning = Bu işlem etiketi kaldırır ve imajı Docker daemon üzerinden siler. İşlem geri alınamaz; başka imajlar tarafından kullanılan katmanlar korunur.
docker-delete-force = Silmeye zorla
docker-delete-force-hover = Konteynerler kullanıyor olsa bile imajı kaldır (daemon'un force bayrağı).
docker-deleting = İmaj siliniyor...
docker-delete-done = { $name } imajı silindi: { $untagged } etiket kaldırıldı, { $deleted } katman silindi.
docker-delete-failed = İmaj silinemedi: { $error }
docker-delete-container = Konteyneri sil
docker-delete-volume = Birimi sil
docker-delete-container-confirm = { $name } ({ $size } yazılabilir katman, { $extra } günlük) konteyneri, Docker daemon üzerinden silinsin mi?
docker-delete-volume-confirm = { $name } ({ $size }) birimi, Docker daemon üzerinden silinsin mi?
docker-delete-container-warning = Bu işlem konteyneri Docker daemon üzerinden kalıcı olarak kaldırır. İşlem geri alınamaz.
docker-delete-volume-warning = Bu işlem birimi ve verilerini Docker daemon üzerinden kalıcı olarak kaldırır. İşlem geri alınamaz.
docker-delete-container-force-hover = Konteyner hâlâ çalışıyor olsa bile kaldır (daemon'un force bayrağı).
docker-delete-volume-force-hover = Konteynerler kullanıyor olsa birimi kaldır (daemon'un force bayrağı).
docker-deleting-container = Konteyner siliniyor...
docker-deleting-volume = Birim siliniyor...
docker-delete-container-done = { $name } konteyneri silindi.
docker-delete-volume-done = { $name } birimi silindi.
docker-delete-container-failed = Konteyner silinemedi: { $error }
docker-delete-volume-failed = Birim silinemedi: { $error }
docker-hdr-created = Oluşturulma
docker-hdr-refs = Ref'ler
docker-delete-title-multi = Docker imajlarını sil
docker-delete-container-multi = Konteynerleri sil
docker-delete-volume-multi = Birimleri sil
docker-delete-confirm-multi = { $count } imaj, Docker daemon üzerinden silinsin mi (toplam { $size })?
docker-delete-container-confirm-multi = { $count } konteyner (yazılabilir katman { $size }, günlük { $extra } toplam), Docker daemon üzerinden silinsin mi?
docker-delete-volume-confirm-multi = { $count } birim, Docker daemon üzerinden silinsin mi (toplam { $size })?
docker-delete-more = ... ve { $count } tane daha
docker-delete-done-multi = { $count } imaj silindi: { $untagged } etiket kaldırıldı, { $deleted } katman silindi.
docker-delete-container-done-multi = { $count } konteyner silindi.
docker-delete-volume-done-multi = { $count } birim silindi.
docker-delete-partial-multi = { $succeeded } / { $count } silindi, { $failed } başarısız. İlk hata: { $error }
badge-docker = Docker Veri Dizini
badge-docker-vm = Docker Sanal Diski
badge-docker-area = Docker { $area } Deposu

# Cleanup
vis-mode-cleanup = 🧹 Temizlik
cleanup-desc = Bu taramada bulunan ve yeri geri kazanılabilecek bilinen dizinler: çöp kutusuna taşıyabileceğiniz derleme dosyaları ve önbellekler ile kendi araçlarıyla temizlenmesi daha iyi olan sistem önbellekleri.
cleanup-summary = { $count } konumda { $size } boşaltılabilir
cleanup-regenerable-total = { $size } doğrudan geri kazanılabilir
cleanup-tool-total = { $size } sistem araçlarıyla temizlenmeli
cleanup-tier-regenerable = Yeniden oluşturulabilir
cleanup-tier-tool = Sistem aracı
cleanup-empty = Bu taramada temizlenecek bilinen bir şey yok.
cleanup-analyzing = Taramada temizlenecek öğeler aranıyor...
cleanup-run-command = Terminalde çalıştırın:
cleanup-copy = Kopyala
cleanup-copied = Komut panoya kopyalandı.
cleanup-age-days = { $days } gün
cleanup-age-fresh = Yeni
cleanup-toast = 🗑 { $size } geri kazanılabilir alan bulundu — incelemek için Temizlik sekmesini açın.
cleanup-hdr-tier = Tür
cleanup-hdr-title = Ne
cleanup-hdr-path = Konum
cleanup-hdr-age = Yaş
cleanup-hdr-action = İşlem

# Messages, plots, and what the cleanup tab finds
toast-snapshot-loaded = Anlık görüntü yüklendi: { $name }
toast-snapshot-saved = Anlık görüntü kaydedildi: { $name }
toast-snapshot-load-failed = Anlık görüntü yüklenemedi: { $error }
toast-snapshot-save-failed = Anlık görüntü kaydedilemedi: { $error }
toast-trashed = Çöp kutusuna taşınan: { $count }
toast-trash-failed = Çöp kutusuna taşınamayan: { $count }
toast-deleted = Kalıcı olarak silinen: { $count }
toast-delete-failed = Silinemeyen: { $count }
toast-hardlinked = Sabit bağlantıyla değiştirilen: { $count }
toast-softlinked = Sembolik bağlantıyla değiştirilen: { $count }
toast-link-failed = Bağlantıyla değiştirilemeyen: { $count }
toast-permission-denied = İzin reddedildi: { $count }. Yükseltilmiş ayrıcalıklarla çalıştırmayı deneyin.
file-dialog-all = Tüm dosyalar
file-dialog-compressed = Sıkıştırılmış anlık görüntü
file-dialog-plain = Sıkıştırılmamış anlık görüntü
modal-about-privacy = Gizlilik Politikası
extensions-none = (uzantısız)
plot-no-files = Çizilecek dosya verisi yok.
plot-folder-empty = Seçili klasörde çizilecek bir şey yok.
plot-folder = Klasör: { $name }
plot-other = Diğer
plot-axis-children = Klasör içeriği
plot-axis-cumulative = Birikimli boyut
plot-waste-no-scan = Henüz yinelenen dosya verisi yok. Önce yinelenen dosya bulucuda bir tarama çalıştırın.
plot-waste-none = Burada yer israf eden yinelenen dosya yok.
plot-waste-total = Toplam israf edilen alan:
plot-axis-extension = Dosya uzantısı
plot-axis-wasted = İsraf edilen alan
plot-box-too-few = Hiçbir uzantıda kutu grafiği için yeterli dosya yok.
plot-axis-top-extensions = En sık görülen uzantılar
plot-axis-size = Dosya boyutu
plot-axis-size-range = Dosya boyutu aralığı
plot-axis-count = Dosya sayısı
plot-axis-age = Son değişiklikten bu yana gün
plot-axis-space = Disk alanı
plot-axis-modified = Değiştirilen dosyalar
plot-time-empty = Çizilecek değişiklik zamanı yok.
plot-time-hint = İki zaman çizelgesi birlikte yakınlaşır ve kayar.
plot-top-files = En büyük 5.000 dosya
cleanup-what-cache = { $name } önbelleği
cleanup-what-rust = Rust derleme dosyaları
cleanup-what-node = Node.js paketleri
cleanup-what-venv = Python sanal ortamı
cleanup-what-thumbnails = Küçük resimler
cleanup-what-journal = systemd günlüğü
cleanup-hint-command = `{ $command }` ile geri yüklenir.
cleanup-hint-download = Gerektiğinde yeniden indirilir.
cleanup-hint-rebuild = Gerektiğinde yeniden oluşturulur.
cleanup-hint-venv = Projenin gereksinimlerinden yeniden oluşturulur.
cleanup-hint-packages = Artık kurulu olmayan paketleri kaldırır.
cleanup-hint-journal = En son 100 MB'ı tutar.

# --- The bars around the explorer and the treemap ---
filter-hint = Dosya ve klasörleri filtrele
color-by = Renk ölçütü
color-by-type = Tür
color-by-age = Yaş
color-by-folder = Klasör
extensions-other = Diğer her şey
details-bytes = { $count } bayt
details-share = Bu taramanın { $share } kadarı
status-selected = { $size } seçildi
age-month = 1 aydan az
age-half-year = 1–6 ay
age-year = 6–12 ay
age-two-years = 1–2 yıl
age-older = 2 yıldan fazla
age-unknown = Tarihsiz
