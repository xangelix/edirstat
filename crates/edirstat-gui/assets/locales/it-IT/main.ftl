# Menu Bar Dropdowns
file = File
view = Visualizza
help = Aiuto

# Menu Bar Actions
new-scan = 🔍 Nuova analisi
save-snapshot = 💾 Salva istantanea
load-snapshot = 📂 Carica istantanea

# Menu Bar Status
idle = Inattivo

# View Menu Options
monospace-paths = 🅰 Percorsi a spaziatura fissa
highlight-duplicates = ✨ Evidenzia duplicati
treemap-borders = 🔳 Bordi della treemap
treemap-style =  Stile della treemap
treemap-classic = Classico
treemap-style-flat = Piatto
treemap-style-vertical = Gradiente verticale
treemap-style-offset-vertical = Gradiente verticale sfalsato
treemap-style-diagonal = Gradiente diagonale
treemap-style-cushion = Ombreggiatura cushion
deletion-confirmation = 🗑 Conferma eliminazione
trash-confirmation = ♻ Conferma spostamento nel cestino
time-format = 🕒 Formato orario
size-metric = 💽 Dimensioni
size-on-disk = Dimensioni su disco
size-logical = Dimensione logica
language = 💬 Lingua
layout-mode = Modalità layout:
classic-layout = Layout classico
windirstat-layout = Layout WinDirStat
vis-mode-treemap = 🔲 Treemap
vis-mode-plots = 📊 Grafici
select-plot-label = Seleziona grafico:
vis-mode-deduplicator = 👥 Ricerca duplicati

# Panel Toggles
toggle-left-panel = { $collapsed ->
    [true] ▶ Mostra pannello sinistro
   *[false] ◀ Nascondi pannello sinistro
}

toggle-right-panel = { $collapsed ->
    [true] { $is_classic ->
        [true] ◀ Mostra pannello destro
       *[false] ▶ Mostra pannello estensioni
    }
   *[false] { $is_classic ->
        [true] ▶ Nascondi pannello destro
       *[false] ◀ Nascondi pannello estensioni
    }
}

collapse-all = ⏏ Comprimi tutto
about = ℹ Informazioni su eDirStat
web-not-available = Funzionalità non disponibile nella versione web

# Status Indicators
scanning-disk = Analisi del disco...
scan-complete = ✓ Analisi completata
scan-cancelled = Analisi annullata
worker-threads = ⚡ { $count } Thread di lavoro
worker-threads-hover = Il numero di core CPU paralleli con work-stealing allocati per l'esplorazione delle cartelle.

# Stats Panel (Bottom)
directories-count = Cartelle: { $count }
files-count = File: { $count }
total-size = { $size }
elapsed-time = Tempo: { $time }
scan-speed = Velocità: { $speed }/s

# Selection Info

# Plot Types
plot-size-distribution = 📊 Distribuzione dimensioni file
plot-age-size = 🌌 Età file vs Dimensione file
plot-dir-composition = 🍰 Composizione cartelle
plot-extension-boxplot = 📦 Dimensioni file per estensione
plot-temporal-timeline = ⏱ Cronologie temporali collegate
plot-deduplicator-waste = 👥 Spazio duplicati sprecato per estensione

# --- Deduplicator Strings ---
dedup-desc = Trova e rimuovi in sicurezza i file identici byte per byte utilizzando hash BLAKE3 crittograficamente sicuri.
dedup-how-it-works = ℹ Come funziona
dedup-min-size = Dimensione min file:
dedup-ignore-system = Ignora file di sistema
dedup-ignore-hidden = Ignora file nascosti
dedup-start-scan = ⚡ Avvia ricerca duplicati
dedup-scan-first = Analizza prima una cartella.
dedup-cancelled-msg = L'analisi è stata annullata. Avvia una nuova analisi per trovare i duplicati.
dedup-analyzing = Analisi dei file...
dedup-no-duplicates = Nessun duplicato trovato. Prova a ridurre la dimensione minima del file o analizza un'altra cartella.
no-permission = Nessun permesso
hardlink-badge = Hardlink
dedup-select-items = 🎯 Seleziona elementi...
dedup-select-all-but-oldest = 🎯 Tutti tranne il più vecchio
dedup-select-all-but-newest = 🎯 Tutti tranne il più recente
dedup-select-all-but-shortest = 🎯 Tutti tranne il percorso più corto
dedup-select-all-but-rootmost = 🎯 Tutti tranne il più vicino alla radice
dedup-select-all-but-longest = 🎯 Tutti tranne il percorso più lungo
dedup-pref-dir-pattern = Modello cartella preferito:
dedup-select-all-but-pref = 🎯 Tutti tranne la cartella preferita
dedup-clear-selection = ❌ Cancella selezione
dedup-link-menu = 🔗 Collega... ({ $count } file)
dedup-link-menu-disabled = 🔗 Collega... (0 file)
dedup-link-hardlinks = 🔗 Sostituisci selezionati con Hardlink
dedup-link-softlinks = 🔗 Sostituisci selezionati con Softlink (collegamenti simbolici)
dedup-remove-menu = 🗑 Rimuovi... ({ $count } file, { $size })
dedup-remove-menu-disabled = 🗑 Rimuovi... (0 file)
dedup-remove-trash = ♻ Sposta selezionati nel cestino
dedup-remove-delete = 🗑 Elimina selezionati permanentemente
dedup-warning-title = ⚠ AVVISO PERDITA DATI
dedup-warning-desc = { $count ->
    [one] Eliminazione di tutte le versioni di 1 file
   *[other] Eliminazione di tutte le versioni di { $count } file
}
dedup-warning-no-original = Nessuna copia originale rimarrà:
dedup-warning-details = Hai selezionato sia l'originale sia tutte le copie duplicate per i file elencati di seguito. La loro eliminazione comporterà probabilmente una perdita permanente di dati:
dedup-cancel-hover = Clicca per annullare l'analisi
scan-cancel-hover = Clicca per annullare l'analisi
dedup-current-label = Corrente
dedup-phase1-size = Fase 1/7: Raggruppamento dei file per dimensione...
dedup-phase1-filter = Fase 1/7: Filtro delle esclusioni sui candidati duplicati...
dedup-phase2-prefix = Fase 2/7: Hashing dei prefissi dei file (primi 4KB)...
dedup-phase3-midpoint = Fase 3/7: Hashing dei punti medi dei file...
dedup-phase4-suffix = Fase 4/7: Hashing dei suffissi dei file...
dedup-phase5-multirange = Fase 5/7: Hashing multi-intervallo per file grandi...
dedup-phase6-full = Fase 6/7: Hashing BLAKE3 completo dei candidati rimanenti...
dedup-phase7-validation = Fase 7/7: Validazione finale della marca temporale...
dedup-phase-finished = Finito in { $duration }! Trovati { $count } gruppi duplicati. Spazio potenziale recuperabile: { $space }
dedup-scan-cancelled-with-error = Analisi annullata: { $error }

# Deduplicator Table Headers
dedup-hdr-filename = Nome file
dedup-hdr-directory = Cartella principale
dedup-hdr-size = Dimensione
dedup-hdr-reclaimable = Recuperabile
dedup-hdr-created = Creato
dedup-hdr-modified = Modificato
dedup-copies-selected = ({ $count ->
    [one] 1 copia selezionata
   *[other] { $count } copie selezionate
})

# --- Explorer Details Panel ---
explorer-deselect-hover = Deseleziona elementi
explorer-selected-items-count = { $count ->
    [one] 1 elemento selezionato
   *[other] { $count } elementi selezionati
}
explorer-actions-title = Azioni
explorer-actions-operations = Operazioni:
explorer-action-refresh-hover = Aggiorna tutte le sotto-cartelle selezionate
explorer-grid-type = Tipo:
explorer-grid-size = Dimensione:
explorer-grid-items = Elementi:
explorer-grid-files = File:
explorer-grid-subdirs = Sotto-cartelle:
explorer-grid-user = Utente:
explorer-grid-group = Gruppo:
explorer-grid-permissions = Permessi:
explorer-grid-path = Percorso completo:

# Explorer Type Names
type-symlink = Collegamento simbolico
type-directory = Cartella
type-file = File

# Explorer Actions
explorer-action-copy-path = 📋 Copia percorso
explorer-action-open-file = 📄 Apri file
explorer-action-open-manager = 🗁 Apri gestore file
explorer-action-refresh-subtree = 🔄 Aggiorna sotto-albero
explorer-action-move-trash = ♻ Sposta nel cestino
explorer-action-delete-permanently = 🗑 Elimina permanentemente
explorer-action-refresh-directory = 🔄 Aggiorna cartella

# Explorer Empty State
explorer-empty-state = Clicca su 'Nuova analisi' per esplorare l'uso del disco.
explorer-no-matches = Nessun nome corrisponde a “{ $query }”.
choose-an-option = Scegli un'opzione
load-demo = 👁 Carica snapshot di demo
placeholder-treemap = Il file system scansionato verrà visualizzato qui come mappa ad albero.
placeholder-plots = Il file system analizzato verrà rappresentato graficamente qui.

# Treemap Zoom & Navigation
zoom-up = ⏶ Su
zoom-reset = ❌ Ripristina
zoom-to-dir = 🔍 Metti a fuoco nel Treemap
zoom-up-level = ⏶ Sali di un livello
zoom-empty-dir = La cartella è vuota

# --- Extensions Panel ---
extensions-header = Estensioni
extensions-empty = Nessuna statistica ancora raccolta.
extensions-hover-files = File: { $count }

# --- Operations (Context Actions) ---
op-up-one-level = Sali di un livello
op-zoom-treemap = Metti a fuoco nel Treemap
op-refresh-entire-scan = Aggiorna analisi completa
op-refresh-directory = Aggiorna cartella
op-scan-folder = Analizza questa cartella
op-open-file = Apri file
op-open-file-manager = Apri nel gestore file
op-open-terminal = Apri terminale qui
op-copy-path = Copia percorso
op-copy-name = Copia nome
op-move-trash = Sposta nel cestino
op-permanently-delete = Elimina permanentemente
operation-one = Seleziona prima un solo elemento
operation-at-least-one = Seleziona prima almeno un elemento

# Toast Notifications
toast-already-root = Sei già al livello principale
toast-navigated-up = Sali di un livello navigato
toast-zoomed-treemap = Treemap focalizzato sulla cartella
toast-refreshing-scan = Aggiornamento dell'analisi in corso...
toast-refreshing-dir = Aggiornamento delle cartelle selezionate...
toast-opened-file = Aperto: { $path }
toast-failed-open-file = Impossibile aprire il file: { $error }
toast-opened-manager = Aperto nel gestore file: { $path }
toast-failed-open-manager = Impossibile aprire nel gestore file: { $error }
toast-opened-terminal = Terminale aperto in: { $path }
toast-failed-open-terminal = Impossibile aprire il terminale: { $error }
toast-copied-paths = { $count ->
    [one] 1 percorso copiato negli appunti
   *[other] { $count } percorsi copiati negli appunti
}
toast-copied-names = { $count ->
    [one] 1 nome copiato negli appunti
   *[other] { $count } nomi copiati negli appunti
}

# --- Modals ---
modal-remember-confirmation = Ricorda la conferma per tutti i file e le cartelle future
modal-process-multiple = Stai per elaborare { $count } file/elementi:
modal-process-single = Stai per elaborare il seguente percorso:
# Confirm Deletion/Trash/Link Modals
modal-delete-title = ⚠ AVVISO ELIMINAZIONE PERMANENTE
modal-delete-header = ⚠ Avviso di eliminazione permanente!
modal-delete-info = Dimensione totale: { $size }
modal-delete-warning = Questa è un'eliminazione ricorsiva. Tutti i file, le cartelle e le sotto-cartelle sotto i percorsi selezionati verranno eliminati permanentemente e non potranno essere recuperati (saltando il cestino).
modal-delete-checkbox = Capisco che i file verranno eliminati permanentemente e non potranno essere recuperati.
modal-delete-confirm = 🗑 Sì, elimina permanentemente

modal-trash-title = ♻ SPOSTA NEL CESTINO
modal-trash-header = ♻ Sposta nel cestino
modal-trash-info = Dimensione totale: { $size }
modal-trash-warning = Questo sposterà i percorsi selezionati e tutti i loro contenuti nel cestino del sistema, da dove potranno essere recuperati o eliminati permanentemente in seguito.
modal-trash-checkbox = Confermo che desidero spostare questo elemento nel cestino.
modal-trash-confirm = ♻ Sì, sposta nel cestino

modal-delete-duplicates-title = ⚠ AVVISO DEDUPLICAZIONE PERMANENTE
modal-delete-duplicates-header = ⚠ Avviso di eliminazione permanente duplicati!
modal-delete-duplicates-info = Spazio totale da recuperare: { $size }
modal-delete-duplicates-warning = Tutti i file selezionati verranno eliminati permanentemente e non potranno essere recuperati (saltando il cestino).
modal-delete-duplicates-checkbox = Capisco che i file verranno eliminati permanentemente e non potranno essere recuperati.
modal-delete-duplicates-confirm = 🗑 Sì, elimina selezionati permanentemente

modal-trash-duplicates-title = ♻ SPOSTA DUPLICATI NEL CESTINO
modal-trash-duplicates-header = ♻ Sposta duplicati nel cestino
modal-trash-duplicates-info = Spazio totale da recuperare: { $size }
modal-trash-duplicates-warning = Tutti i file selezionati verranno spostati nel cestino del sistema.
modal-trash-duplicates-checkbox = Confermo che desidero spostare questi file nel cestino.
modal-trash-duplicates-confirm = ♻ Sì, sposta selezionati nel cestino

modal-hardlink-duplicates-title = 🔗 SOSTITUISCI DUPLICATI CON HARDLINK
modal-hardlink-duplicates-header = 🔗 Sostituisci duplicati con Hardlink
modal-hardlink-duplicates-info = Totale file da elaborare: { $count }. Dimensione virtuale cumulata: { $size }
modal-hardlink-duplicates-warning = Questo eliminerà i file duplicati selezionati e li sostituirà con hardlink a livello di file system que puntano al file originale rimanente in ciascun gruppo. Ciò conserva visivamente i file liberando spazio di archiviazione fisico reale.
modal-hardlink-duplicates-checkbox = Confermo que desidero sostituire i file selezionati con hardlink.
modal-hardlink-duplicates-confirm = 🔗 Sì, sostituisci con Hardlink

modal-softlink-duplicates-title = 🔗 SOSTITUISCI DUPLICATI CON COLLEGAMENTI SIMBOLICI
modal-softlink-duplicates-header = 🔗 Sostituisci duplicati con collegamenti simbolici
modal-softlink-duplicates-info = Totale file da elaborare: { $count }. Dimensione virtuale cumulata: { $size }
modal-softlink-duplicates-warning = Questo eliminerà i file duplicati selezionati e li sostituirà con collegamenti simbolici (softlink) a livello di file system che puntano al file originale rimanente in ciascun gruppo. Ciò conserva visivamente i file liberando spazio di archiviazione fisico reale.
modal-softlink-duplicates-checkbox = Confermo che desidero sostituire i file selezionati con collegamenti simbolici.
modal-softlink-duplicates-confirm = 🔗 Sì, sostituisci con collegamenti simbolici

# Path Does Not Exist Modal
modal-path-not-exist-title = ❌ Il percorso non esiste!
modal-path-not-exist-msg = Errore: Il percorso che stai tentando di eliminare non esiste sul disco.
modal-close-btn = Chiudi
modal-details-label = Dettagli: 
modal-cancel-btn = Annulla

# Elevation Recommended Modal
modal-elevation-title = ⚠ Elevazione consigliata
modal-elevation-desc = eDirStat viene eseguito con privilegi utente standard per impostazione predefinita. Tuttavia, Windows limita strettamente l'accesso diretto all'handle fisico del disco agli account amministratore.
modal-elevation-mft-disabled = Driver NTFS MFT di Windows disabilitato
modal-elevation-mft-desc = Senza privilegi di amministratore, lo scanner MFT diretto non può essere inizializzato. L'analisi dei file utilizzerà il driver di attraversamento standard alternativo, riducendo le prestazioni dell'analisi fino a 20 volte.
modal-elevation-relaunch-prompt = Vuoi riavviare l'applicazione con privilegi di amministratore adesso?
modal-elevation-continue-std = Continua come utente standard
modal-elevation-relaunch-btn = 🛡 Riavvia come amministratore

# About Modal
modal-about-title = ℹ Informazioni su eDirStat
modal-about-author = Di: Cody Wyatt Neiman (xangelix) <neiman@cody.to>
modal-about-license-btn = 📜 Licenza (MIT)
modal-about-desc1 = Uno strumento ad alte prestazioni per l'analisi dello spazio su disco e la deduplicazione scritto in Rust.
modal-about-desc2 = Offre attraversamento parallelo delle cartelle tramite work-stealing, istantanee compresse senza analisi della disposizione per la deserializzazione, e treemap interattive e reattive.
modal-about-desc3 = Il deduplicatore integrato esegue una pipeline di hashing crittografico multifase per isolare in sicurezza i gruppi duplicati, calcolare lo spazio recuperabile e rispettare gli hardlink a livello di sistema.
modal-about-licenses-btn = Visualizza licenze open source
modal-about-version = v{ $version }

# How Deduplication Works Modal
modal-how-dedup-title = ℹ Come funziona la deduplicazione
modal-how-dedup-desc1 = Invece di confrontare direttamente i byte di ogni file (il che richiederebbe scansioni lente O(N²) in coppia), questo sistema utilizza una pipeline ottimizzata a 7 fasi per identificar i contenuti identici in modo sicuro ed efficiente.
modal-how-dedup-pipeline-title = La pipeline a 7 fasi:
modal-how-dedup-why-title = Perché questo è sufficiente?
modal-how-dedup-why-desc1 = Questo filtro multifase garantisce che vengano letti interamente solo i file con dimensione, prefisso, punto medio, suffisso e campioni di blocchi distribuiti identici. Infine, il confronto di un hash crittografico BLAKE3 a 256 bit offre un profilo di sicurezza paragonabile ai protocolli di trasferimento sicuri del settore, eliminando la necessità di lenti confronti byte per byte in coppia.

# How Deduplication Works Steps
modal-how-dedup-step1-title = 1. Partizionamento per dimensione
modal-how-dedup-step1-desc = I file sono raggruppati per la loro dimensione esatta in byte. Qualsiasi file con una dimensione unica viene scartato immediatamente, saltando completamente l'I/O del disco.
modal-how-dedup-step2-title = 2. Hashing del prefisso
modal-how-dedup-step2-desc = Vengono calcolati gli hash dei primi 4KB dei candidati rimanenti. Questo permette di filtrare rapidamente i file con intestazioni o formati di metadati differenti.
modal-how-dedup-step3-title = 3. Hashing del punto medio
modal-how-dedup-step3-desc = Viene calcolato l'hash di un blocco di 4KB al centro dei file rimanenti, rilevando differenze strutturali interne.
modal-how-dedup-step4-title = 4. Hashing del suffisso
modal-how-dedup-step4-desc = Vengono calcolati gli hash degli ultimi 4KB di dati. Questo è altamente efficace nell'identificare differenze nelle parti finali o nei metadati.
modal-how-dedup-step5-title = 5. Hashing multi-intervallo
modal-how-dedup-step5-desc = I file di grandi dimensioni (oltre 100MB) vengono sottoposti a campionamento periodico di blocchi su tutta la loro lunghezza per verificare la coerenza del contenuto senza leggere l'intero file.
modal-how-dedup-step6-title = 6. Hashing BLAKE3 completo
modal-how-dedup-step6-desc = Per i candidati rimanenti, viene calcolato un hash crittografico BLAKE3 completo. A causa dell'elevata resistenza alle collisioni di uno spazio a 256 bit, hash corrispondenti indicano un'astronomica improbabilità che i file differiscano, fornendo una prova di identità altamente affidabile senza richiedere confronti in coppia.
modal-how-dedup-step7-title = 7. Validazione della marca temporale
modal-how-dedup-step7-desc = Appena prima di visualizzare o eseguire qualsiasi azione di deduplicazione, l'applicazione verifica le marche temporali dei file sul disco per proteggersi da modifiche avvenute dopo la generazione dell'istantanea.

# Open Source Licenses Modal
modal-licenses-title = 📜 Licenze Open Source
modal-licenses-tab-app = eDirStat (MIT)
modal-licenses-tab-deps = Librerie di terze parti
modal-licenses-app-desc = eDirStat è un software open source distribuito con licenza MIT:
modal-licenses-desc = Le seguenti librerie e crate di terze parti sono utilizzate in questa applicazione:
modal-licenses-copy-btn = 📋 Copia licenza
modal-licenses-copy-all-btn = 📋 Copia licenze

# Processing Modal
modal-processing-title = ⏳ Elaborazione...
modal-processing-deletion = Eliminazione di file e directory...
modal-processing-trash = Spostamento di file e directory nel cestino...
modal-processing-hardlink = Sostituzione dei duplicati con hardlink...
modal-processing-softlink = Sostituzione dei duplicati con softlink...

# Explorer Column Headers
explorer-hdr-name = Nome
explorer-hdr-percentage = Percentuale
explorer-hdr-size = Dimensione
explorer-hdr-items = Elementi
explorer-hdr-files = File
explorer-hdr-subdirs = Sotto-cart.
explorer-hdr-created = Creato
explorer-hdr-modified = Modificato

# Update Checker
update-checking = Verifica aggiornamenti in corso...
update-available = Nuova versione { $version } disponibile!
update-up-to-date = L'applicazione è aggiornata
update-failed = Verifica aggiornamenti fallita: { $error }

# Themes
theme = 🎨 Tema
theme-dark = Scuro
theme-high-contrast = Contrasto elevato
theme-light = Chiaro
theme-system = Sistema

# New Scan Options Modal
modal-scan-options-title = Opzioni nuova analisi
modal-scan-options-header = Avvia una nuova analisi
modal-scan-options-path-label = Percorso della cartella da analizzare:
modal-scan-options-paste-tooltip = Incolla dagli appunti
modal-scan-options-browse-tooltip = Sfoglia cartella...
modal-scan-options-scan-btn = Analizza
modal-scan-options-cancel-btn = Annulla
modal-scan-options-same-filesystem = Limita l'analisi allo stesso filesystem/volume
modal-scan-options-drives-header = 💽 Unità di archiviazione e volumi
modal-scan-options-refresh-tooltip = Aggiorna unità di archiviazione
modal-scan-options-root-system = Sistema principale
modal-scan-options-selected-badge = ✅ Selezionato
modal-scan-options-free-of = { $free } liberi su { $total }
modal-scan-options-subtitle = Seleziona un volume di archiviazione, una posizione rapida o una cartella personalizzata da analizzare.
modal-scan-options-quick-access = 📍 Accesso rapido
modal-scan-options-path-hint = /percorso/da/analizzare
modal-scan-options-hint = ℹ Seleziona un'unità in alto o inserisci il percorso di una cartella.
modal-scan-options-sandbox-auth = 🔒 Accesso Sandbox richiesto — Fai clic su Scansiona per concedere l'accesso
modal-scan-options-valid-dir = ✅ Cartella valida — Pronta per la scansione
modal-scan-options-points-to-file = ⚠ Il percorso punta a un file — seleziona una cartella.
modal-scan-options-dir-not-exist = ⚠ La cartella non esiste nel file system.
quick-loc-home = 🏠 Home
quick-loc-documents = 📄 Documenti
quick-loc-downloads = 📥 Download
quick-loc-desktop = 🖥 Scrivania
quick-loc-pictures = 🖼 Immagini
search-use-regex = Usa espressione regolare (Regex)
search-match-case = Distingui maiuscole/minuscole
dedup-pref-dir-hint = es. /home/user/Archive

file-menu-close = Chiudi scansione
file-menu-quit = Esci

badge-dataless-cloud = File cloud / senza dati locali
badge-symlink = Collegamento simbolico
badge-special-file = File speciale (Pipe / Socket / Dispositivo)
badge-permission-denied = Accesso negato

# Docker Disk Usage
vis-mode-docker = 📦 Docker
docker-desc = Uso del disco dell'installazione Docker locale, letto direttamente dalla directory dei dati su disco — nessuna connessione al daemon richiesta.
docker-no-install = Nessuna installazione Docker rilevata su questa macchina.
docker-env-roots-title = Directory dei dati
docker-env-vmdisks-title = Dischi della macchina virtuale
docker-env-socket = Socket del daemon:
docker-env-roots-header = Radici dei dati ({ $count })
docker-env-vmdisks-header = Dischi delle macchine virtuali ({ $count })
docker-kind-overlay2 = overlay2
docker-kind-containerd = containerd (archivio immagini)
docker-kind-unknown = layout sconosciuto
docker-kind-overlay = overlay
docker-kind-aufs = aufs
docker-kind-btrfs = btrfs
docker-kind-zfs = zfs
docker-kind-devicemapper = devicemapper
docker-kind-vfs = vfs
docker-kind-windowsfilter = windowsfilter
docker-scope-system = di sistema
docker-scope-rootless = rootless
docker-readable = ✅ leggibile
docker-not-readable = ❌ non leggibile
docker-vm-size = { $apparent } apparenti, { $allocated } allocati su disco
docker-vm-note = 💽 Docker Desktop conserva tutti i dati nel disco della VM sopra; il contenuto non può essere attribuito dall'host.
docker-needs-elevated = ⚠ Una directory dei dati Docker è stata trovata ma non è leggibile. Avvia eDirStat con privilegi elevati (sudo o amministratore) per analizzarla.
docker-unsupported-layout = Questa radice dati di Docker usa un layout di archiviazione che eDirStat non può ancora analizzare (per ora solo overlay2).
docker-analyze = ⚡ Analizza
docker-analyzing = Analisi della directory dei dati Docker in corso...
docker-error = Inventario Docker non riuscito: { $error }
docker-lbl-images = Dati delle immagini
docker-lbl-shared = Layer condivisi
docker-lbl-unique = Dati delle immagini unici
docker-lbl-containers = RW dei container
docker-lbl-volumes = Volumes
docker-lbl-build-cache = Build Cache
docker-lbl-logs = Log dei container
docker-lbl-reclaimable = Recuperabile
docker-section-images = Immagini
docker-section-containers = Container
docker-section-volumes = Volumi
docker-hdr-id = ID
docker-hdr-shared = Condiviso
docker-hdr-exclusive = Esclusivo
docker-hdr-layers = Layer
docker-hdr-rw = Dimensione RW
docker-hdr-log = Dimensione log
docker-no-entries = Nessuna voce.
docker-warnings-title = ⚠ Avvisi
docker-warn-large-log = Il container '{ $container }' ha un file di log di grandi dimensioni ({ $size }).
docker-warn-unref-layer = Il layer { $cache_id } non è referenziato da alcuna immagine ({ $size } recuperabili).
docker-warn-root-unreadable = La directory dei dati { $path } non è leggibile (privilegi elevati richiesti).
docker-warn-metadata = Problema nei metadati: { $detail }
docker-warn-containerd-partial = L'image store containerd è in uso: immagini e layer non possono essere attribuiti dal disco (supporto API Docker pianificato); questo inventario copre solo container, log, volumi e cache di build.
docker-source-disk = scansione del disco
docker-source-partial = scansione del disco (parziale)
docker-source-api = API di Docker
docker-collected-at = Raccolto il { $time }
docker-refresh = 🔄 Aggiorna
docker-no-snapshot-data = Questo snapshot non contiene dati Docker.
docker-sandbox-unavailable = L'integrazione Docker dal vivo non è disponibile nella versione App Store di eDirStat, ma gli snapshot raccolti su altre macchine possono comunque essere consultati qui.
docker-delete = Elimina
docker-delete-title = Elimina immagine Docker
docker-delete-confirm = Eliminare l'immagine Docker { $name } ({ $size }) tramite il demone Docker?
docker-delete-warning = Questa azione rimuove il tag ed elimina l'immagine tramite il demone Docker. L'operazione non può essere annullata; i layer ancora usati da altre immagini vengono conservati.
docker-delete-force = Forza rimozione
docker-delete-force-hover = Rimuovi l'immagine anche se dei container la usano (flag force del demone).
docker-deleting = Eliminazione dell'immagine in corso...
docker-delete-done = Immagine { $name } eliminata: { $untagged } tag rimossi, { $deleted } layer eliminati.
docker-delete-failed = Impossibile eliminare l'immagine: { $error }
docker-delete-container = Elimina container
docker-delete-volume = Elimina volume
docker-delete-container-confirm = Eliminare il container { $name } (layer scrivibile { $size }, log { $extra }) tramite il demone Docker?
docker-delete-volume-confirm = Eliminare il volume { $name } ({ $size }) tramite il demone Docker?
docker-delete-container-warning = Questa azione rimuove definitivamente il container tramite il demone Docker. L'operazione non può essere annullata.
docker-delete-volume-warning = Questa azione rimuove definitivamente il volume e i suoi dati tramite il demone Docker. L'operazione non può essere annullata.
docker-delete-container-force-hover = Rimuovi il container anche se è in esecuzione (flag force del demone).
docker-delete-volume-force-hover = Rimuovi il volume anche se dei container lo usano (flag force del demone).
docker-deleting-container = Eliminazione del container in corso...
docker-deleting-volume = Eliminazione del volume in corso...
docker-delete-container-done = Container { $name } eliminato.
docker-delete-volume-done = Volume { $name } eliminato.
docker-delete-container-failed = Impossibile eliminare il container: { $error }
docker-delete-volume-failed = Impossibile eliminare il volume: { $error }
docker-hdr-created = Creato
docker-hdr-refs = Ref
docker-delete-title-multi = Elimina immagini Docker
docker-delete-container-multi = Elimina container
docker-delete-volume-multi = Elimina volumi
docker-delete-confirm-multi = Eliminare { $count } immagini ({ $size } totali) tramite il demone Docker?
docker-delete-container-confirm-multi = Eliminare { $count } container (layer scrivibile { $size }, log { $extra } totali) tramite il demone Docker?
docker-delete-volume-confirm-multi = Eliminare { $count } volumi ({ $size } totali) tramite il demone Docker?
docker-delete-more = ... e altri { $count }
docker-delete-done-multi = { $count } immagini eliminate: { $untagged } tag rimossi, { $deleted } layer eliminati.
docker-delete-container-done-multi = { $count } container eliminati.
docker-delete-volume-done-multi = { $count } volumi eliminati.
docker-delete-partial-multi = { $succeeded } di { $count } eliminati, { $failed } non riusciti. Primo errore: { $error }
badge-docker = Directory dei dati Docker
badge-docker-vm = Disco virtuale Docker
badge-docker-area = Archivio Docker { $area }

# Cleanup
vis-mode-cleanup = 🧹 Pulizia
cleanup-desc = Cartelle note di questa analisi il cui spazio può essere recuperato: file di build e cache che puoi spostare nel cestino, più cache di sistema da svuotare preferibilmente con i loro strumenti.
cleanup-summary = Posizioni: { $count }, si possono liberare { $size }
cleanup-regenerable-total = { $size } recuperabili direttamente
cleanup-tool-total = { $size } da pulire con gli strumenti di sistema
cleanup-tier-regenerable = Rigenerabile
cleanup-tier-tool = Strumento di sistema
cleanup-empty = Nessun elemento noto da pulire in questa analisi.
cleanup-analyzing = Ricerca di elementi da pulire nell'analisi...
cleanup-run-command = Esegui in un terminale:
cleanup-copy = Copia
cleanup-copied = Comando copiato negli appunti.
cleanup-age-days = Giorni: { $days }
cleanup-age-fresh = Recente
cleanup-toast = 🗑 Trovati { $size } di spazio recuperabile: apri la scheda Pulizia per esaminarli.
cleanup-hdr-tier = Tipo
cleanup-hdr-title = Cosa
cleanup-hdr-path = Posizione
cleanup-hdr-age = Età
cleanup-hdr-action = Azione

# Messages, plots, and what the cleanup tab finds
toast-snapshot-loaded = Istantanea caricata: { $name }
toast-snapshot-saved = Istantanea salvata: { $name }
toast-snapshot-load-failed = Impossibile caricare l'istantanea: { $error }
toast-snapshot-save-failed = Impossibile salvare l'istantanea: { $error }
toast-trashed = Spostati nel cestino: { $count }
toast-trash-failed = Impossibile spostare nel cestino: { $count }
toast-deleted = Eliminati permanentemente: { $count }
toast-delete-failed = Impossibile eliminare: { $count }
toast-hardlinked = Sostituiti con hardlink: { $count }
toast-softlinked = Sostituiti con softlink: { $count }
toast-link-failed = Impossibile sostituire con link: { $count }
toast-permission-denied = Permesso negato: { $count }. Prova ad avviare con privilegi elevati.
file-dialog-all = Tutti i file
file-dialog-compressed = Istantanea compressa
file-dialog-plain = Istantanea non compressa
modal-about-privacy = Informativa sulla privacy
extensions-none = (nessuna estensione)
plot-no-files = Nessun dato sui file da rappresentare.
plot-folder-empty = La cartella selezionata non contiene nulla da rappresentare.
plot-folder = Cartella: { $name }
plot-other = Altro
plot-axis-children = Contenuto della cartella
plot-axis-cumulative = Dimensione cumulativa
plot-waste-no-scan = Ancora nessun dato sui duplicati. Avvia prima un'analisi in Ricerca duplicati.
plot-waste-none = Qui nessun duplicato spreca spazio.
plot-waste-total = Spazio sprecato totale:
plot-axis-extension = Estensione del file
plot-axis-wasted = Spazio sprecato
plot-box-too-few = Nessuna estensione ha abbastanza file per un box plot.
plot-axis-top-extensions = Estensioni più frequenti
plot-axis-size = Dimensione del file
plot-axis-size-range = Intervallo di dimensione dei file
plot-axis-count = Numero di file
plot-axis-age = Giorni dall'ultima modifica
plot-axis-space = Spazio su disco
plot-axis-modified = File modificati
plot-time-empty = Nessuna data di modifica da rappresentare.
plot-time-hint = Le due linee temporali si ingrandiscono e scorrono insieme.
plot-top-files = I 5.000 file più grandi
cleanup-what-cache = Cache di { $name }
cleanup-what-rust = File di build di Rust
cleanup-what-node = Pacchetti Node.js
cleanup-what-venv = Ambiente virtuale Python
cleanup-what-thumbnails = Miniature
cleanup-what-journal = Journal di systemd
cleanup-hint-command = Si ripristina con `{ $command }`.
cleanup-hint-download = Viene riscaricata quando serve.
cleanup-hint-rebuild = Viene ricreata quando serve.
cleanup-hint-venv = Si ricrea dai requisiti del progetto.
cleanup-hint-packages = Rimuove i pacchetti non più installati.
cleanup-hint-journal = Conserva gli ultimi 100 MB.

# --- The bars around the explorer and the treemap ---
filter-hint = Filtra file e cartelle
color-by = Colore per
color-by-type = Tipo
color-by-age = Età
color-by-folder = Cartella
extensions-other = Tutto il resto
details-bytes = { $count } byte
details-share = { $share } di questa scansione
status-selected = { $size } selezionati
age-month = Meno di un mese
age-half-year = 1–6 mesi
age-year = 6–12 mesi
age-two-years = 1–2 anni
age-older = Oltre 2 anni
age-unknown = Senza data
