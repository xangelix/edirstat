# Menu Bar Dropdowns
file = Bestand
view = Weergave
help = Help

# Menu Bar Actions
new-scan = 🔍 Nieuwe scan
save-snapshot = 💾 Snapshot opslaan
load-snapshot = 📂 Snapshot laden

# Menu Bar Status
idle = Inactief

# View Menu Options
monospace-paths = 🅰 Monospace paden
highlight-duplicates = ✨ Duplicaten markeren
treemap-borders = 🔳 Randen van treemap
treemap-style =  Stijl van treemap
treemap-classic = Klassiek
treemap-style-flat = Vlak
treemap-style-vertical = Verticale gradiënt
treemap-style-offset-vertical = Verschoven verticale gradiënt
treemap-style-diagonal = Diagonale gradiënt
treemap-style-cushion = Kussenschaduw
deletion-confirmation = 🗑 Bevestiging voor verwijderen
trash-confirmation = ♻ Bevestiging voor prullenbak
time-format = 🕒 Tijdnotatie
size-metric = 💽 Groottes
size-on-disk = Grootte op schijf
size-logical = Logische grootte
language = 💬 Taal
layout-mode = Lay-outmodus:
classic-layout = Klassieke lay-out
windirstat-layout = WinDirStat lay-out
vis-mode-treemap = 🔲 Treemap
vis-mode-plots = 📊 Grafieken
select-plot-label = Selecteer grafiek:
vis-mode-deduplicator = 👥 Duplicatenzoeker

# Panel Toggles
toggle-left-panel = { $collapsed ->
    [true] ▶ Linkerpaneel tonen
   *[false] ◀ Linkerpaneel verbergen
}

toggle-right-panel = { $collapsed ->
    [true] { $is_classic ->
        [true] ◀ Rechterpaneel tonen
       *[false] ▶ Extensiepaneel tonen
    }
   *[false] { $is_classic ->
        [true] ▶ Rechterpaneel verbergen
       *[false] ◀ Extensiepaneel verbergen
    }
}

collapse-all = ⏏ Alles inklappen
about = ℹ Over eDirStat
web-not-available = Functie niet beschikbaar in de webversie

# Status Indicators
scanning-disk = Schijf scannen...
scan-complete = ✓ Scan voltooid
scan-cancelled = Scan geannuleerd
worker-threads = ⚡ { $count } Worker-threads
worker-threads-hover = Het aantal parallelle, work-stealing CPU-kernen toegewezen voor het doorzoeken van de map.

# Stats Panel (Bottom)
directories-count = Mappen: { $count }
files-count = Bestanden: { $count }
total-size = { $size }
elapsed-time = Tijd: { $time }
scan-speed = Snelheid: { $speed }/s

# Selection Info

# Plot Types
plot-size-distribution = 📊 Bestandsgrootteverdeling
plot-age-size = 🌌 Bestandsleeftijd vs. Bestandsgrootte
plot-dir-composition = 🍰 Mappencompositie
plot-extension-boxplot = 📦 Bestandsgrootte per extensie
plot-temporal-timeline = ⏱ Gekoppelde chronologische tijdlijnen
plot-deduplicator-waste = 👥 Duplicaatverspilling per extensie

# --- Deduplicator Strings ---
dedup-desc = Vind en verwijder veilig byte-voor-byte identieke bestanden met behulp van cryptografisch veilige BLAKE3-hashes.
dedup-how-it-works = ℹ Hoe het werkt
dedup-min-size = Minimale bestandsgrootte:
dedup-ignore-system = Systeembestanden negeren
dedup-ignore-hidden = Verborgen bestanden negeren
dedup-start-scan = ⚡ Duplicatenscan starten
dedup-scan-first = Scan eerst een map.
dedup-cancelled-msg = Scan is geannuleerd. Start een nieuwe scan om duplicaten te zoeken.
dedup-analyzing = Bestanden analyseren...
dedup-no-duplicates = Geen duplicaten gevonden. Probeer de minimale bestandsgrootte te verlagen of scan een andere map.
no-permission = Geen toestemming
hardlink-badge = Hardlink
dedup-select-items = 🎯 Elementen selecteren...
dedup-select-all-but-oldest = 🎯 Alles behalve oudste
dedup-select-all-but-newest = 🎯 Alles behalve nieuwste
dedup-select-all-but-shortest = 🎯 Alles behalve kortste pad
dedup-select-all-but-rootmost = 🎯 Alles behalve dichtst bij root
dedup-select-all-but-longest = 🎯 Alles behalve langste pad
dedup-pref-dir-pattern = Voorkeurspatroon map:
dedup-select-all-but-pref = 🎯 Alles behalve voorkeursmap
dedup-clear-selection = ❌ Selectie wissen
dedup-link-menu = 🔗 Koppelen... ({ $count } bestanden)
dedup-link-menu-disabled = 🔗 Koppelen... (0 bestanden)
dedup-link-hardlinks = 🔗 Vervang geselecteerde door hardlinks
dedup-link-softlinks = 🔗 Vervang geselecteerde door softlinks
dedup-remove-menu = 🗑 Verwijderen... ({ $count } bestanden, { $size })
dedup-remove-menu-disabled = 🗑 Verwijderen... (0 bestanden)
dedup-remove-trash = ♻ Geselecteerde naar prullenbak verplaatsen
dedup-remove-delete = 🗑 Geselecteerde permanent verwijderen
dedup-warning-title = ⚠ WAARSCHUWING DATA VERLIES
dedup-warning-desc = { $count ->
    [one] Alle versies van 1 bestand worden verwijderd
   *[other] Alle versies van { $count } bestanden worden verwijderd
}
dedup-warning-no-original = Geen origineel exemplaar blijft over:
dedup-warning-details = U heeft zowel het origineel als alle duplicaat-kopieën voor de hieronder vermelde bestanden geselecteerd. Het verwijderen ervan zal waarschijnlijk leiden tot permanent gegevensverlies:
dedup-cancel-hover = Klik om de scan te annuleren
scan-cancel-hover = Klik om de scan te annuleren
dedup-current-label = Actueel
dedup-phase1-size = Fase 1/7: Bestanden groeperen op grootte...
dedup-phase1-filter = Fase 1/7: Uitsluitingen filteren voor duplicaat-kandidaten...
dedup-phase2-prefix = Fase 2/7: Hashing bestands-prefixes (eerste 4KB)...
dedup-phase3-midpoint = Fase 3/7: Hashing bestands-middenpunten...
dedup-phase4-suffix = Fase 4/7: Hashing bestands-suffixes...
dedup-phase5-multirange = Fase 5/7: Multi-range hashing grote bestanden...
dedup-phase6-full = Fase 6/7: Volledige BLAKE3-hashing van resterende kandidaten...
dedup-phase7-validation = Fase 7/7: Definitieve validatie van tijdstempels...
dedup-phase-finished = Voltooid in { $duration }! { $count } duplicaatgroepen gevonden. Potentieel terug te winnen ruimte: { $space }
dedup-scan-cancelled-with-error = Scan is geannuleerd: { $error }

# Deduplicator Table Headers
dedup-hdr-filename = Bestandsnaam
dedup-hdr-directory = Bovenliggende map
dedup-hdr-size = Grootte
dedup-hdr-reclaimable = Terug te winnen
dedup-hdr-created = Gemaakt
dedup-hdr-modified = Gewijzigd
dedup-copies-selected = ({ $count ->
    [one] 1 kopie geselecteerd
   *[other] { $count } kopieën geselecteerd
})

# --- Explorer Details Panel ---
explorer-deselect-hover = Selectie van elementen wissen
explorer-selected-items-count = { $count ->
    [one] 1 Geselecteerd item
   *[other] { $count } Geselecteerde items
}
explorer-actions-title = Acties
explorer-actions-operations = Bewerkingen:
explorer-action-refresh-hover = Vernieuw alle geselecteerde map-subbomen
explorer-grid-type = Type:
explorer-grid-size = Grootte:
explorer-grid-items = Items:
explorer-grid-files = Bestanden:
explorer-grid-subdirs = Submappen:
explorer-grid-user = Gebruiker:
explorer-grid-group = Groep:
explorer-grid-permissions = Machtigingen:
explorer-grid-path = Volledig pad:

# Explorer Type Names
type-symlink = Symbolische koppeling
type-directory = Map
type-file = Bestand

# Explorer Actions
explorer-action-copy-path = 📋 Pad kopiëren
explorer-action-open-file = 📄 Bestand openen
explorer-action-open-manager = 🗁 Bestandsbeheer openen
explorer-action-refresh-subtree = 🔄 Subboom vernieuwen
explorer-action-move-trash = ♻ Naar prullenbak verplaatsen
explorer-action-delete-permanently = 🗑 Permanent verwijderen
explorer-action-refresh-directory = 🔄 Map vernieuwen

# Explorer Empty State
explorer-empty-state = Klik op 'Nieuwe scan' om het schijfgebruik te verkennen.
explorer-no-matches = Geen namen komen overeen met ‘{ $query }’.
choose-an-option = Kies een optie
load-demo = 👁 Laad voorbeeld-demo snapshot
placeholder-treemap = Gescande bestandssysteem wordt hier als treemap weergegeven.
placeholder-plots = Gescande bestandssysteem wordt hier grafisch weergegeven.

# Treemap Zoom & Navigation
zoom-up = ⏶ Omhoog
zoom-reset = ❌ Herstellen
zoom-to-dir = 🔍 Focussen in Treemap
zoom-up-level = ⏶ Een niveau omhoog
zoom-empty-dir = Map is leeg

# --- Extensions Panel ---
extensions-header = Extensies
extensions-empty = Nog geen statistieken verzameld.
extensions-hover-files = Bestanden: { $count }

# --- Operations (Context Actions) ---
op-up-one-level = Niveau omhoog
op-zoom-treemap = Focussen in Treemap
op-refresh-entire-scan = Volledige scan vernieuwen
op-refresh-directory = Map vernieuwen
op-scan-folder = Deze map scannen
op-open-file = Bestand openen
op-open-file-manager = Openen in bestandsbeheer
op-open-terminal = Terminal hier openen
op-copy-path = Pad kopiëren
op-copy-name = Naam kopiëren
op-move-trash = Naar prullenbak verplaatsen
op-permanently-delete = Permanent verwijderen
operation-one = Selecteer eerst precies één element
operation-at-least-one = Selecteer eerst minstens één element

# Toast Notifications
toast-already-root = Al op het hoogste niveau
toast-navigated-up = Niveau omhoog genavigeerd
toast-zoomed-treemap = Treemap gefocust op map
toast-refreshing-scan = Volledige scan vernieuwen...
toast-refreshing-dir = Geselecteerde map(pen) vernieuwen...
toast-opened-file = Geopend: { $path }
toast-failed-open-file = Openen van bestand mislukt: { $error }
toast-opened-manager = Geopend in bestandsbeheer: { $path }
toast-failed-open-manager = Openen in bestandsbeheer mislukt: { $error }
toast-opened-terminal = Terminal geopend op: { $path }
toast-failed-open-terminal = Terminal openen mislukt: { $error }
toast-copied-paths = { $count ->
    [one] 1 pad naar klembord gekopieerd
   *[other] { $count } paden naar klembord gekopieerd
}
toast-copied-names = { $count ->
    [one] 1 naam naar klembord gekopieerd
   *[other] { $count } namen naar klembord gekopieerd
}

# --- Modals ---
modal-remember-confirmation = Bevestiging onthouden voor alle toekomstige bestanden en mappen
modal-process-multiple = U staat op het punt om { $count } bestanden/items te verwerken:
modal-process-single = U staat op het punt het volgende pad te verwerken:
# Confirm Deletion/Trash/Link Modals
modal-delete-title = ⚠ WAARSCHUWING PERMANENTE VERWIJDERING
modal-delete-header = ⚠ Waarschuwing permanente verwijdering!
modal-delete-info = Totale grootte: { $size }
modal-delete-warning = Dit is een recursieve verwijdering. Alle bestanden, mappen en submappen onder de geselecteerde pad(en) worden permanent verwijderd en kunnen niet worden hersteld (de prullenbak wordt omzeild).
modal-delete-checkbox = Ik begrijp dat bestanden permanent worden verwijderd en niet kunnen worden hersteld.
modal-delete-confirm = 🗑 Ja, permanent verwijderen

modal-trash-title = ♻ NAAR PRULLENBAK VERPLAATSEN
modal-trash-header = ♻ Naar prullenbak verplaatsen
modal-trash-info = Totale grootte: { $size }
modal-trash-warning = Dit verplaatst the geselecteerde pad(en) en hun inhoud naar uw systeemprullenbak, waar ze later kunnen worden hersteld of definitief verwijderd.
modal-trash-checkbox = Ik bevestig dat ik dit naar de prullenbak wil verplaatsen.
modal-trash-confirm = ♻ Ja, naar prullenbak verplaatsen

modal-delete-duplicates-title = ⚠ WAARSCHUWING PERMANENTE DUPLICATEN VERWIJDERING
modal-delete-duplicates-header = ⚠ Waarschuwing permanente verwijdering duplicaten!
modal-delete-duplicates-info = Totale terug te winnen ruimte: { $size }
modal-delete-duplicates-warning = Alle geselecteerde bestanden worden permanent verwijderd en kunnen niet worden hersteld (de prullenbak wordt omzeild).
modal-delete-duplicates-checkbox = Ik begrijp dat bestanden permanent worden verwijderd en niet kunnen worden hersteld.
modal-delete-duplicates-confirm = 🗑 Ja, geselecteerde permanent verwijderen

modal-trash-duplicates-title = ♻ DUPLICATEN NAAR PRULLENBAK VERPLAATSEN
modal-trash-duplicates-header = ♻ Duplikaten naar prullenbak verplaatsen
modal-trash-duplicates-info = Totale terug te winnen ruimte: { $size }
modal-trash-duplicates-warning = Alle geselecteerde bestanden worden naar de prullenbak verplaatst.
modal-trash-duplicates-checkbox = Ik bevestig dat ik deze bestanden naar de prullenbak wil verplaatsen.
modal-trash-duplicates-confirm = ♻ Ja, geselecteerde naar prullenbak verplaatsen

modal-hardlink-duplicates-title = 🔗 DUPLICATEN VERVANGEN DOOR HARDLINKS
modal-hardlink-duplicates-header = 🔗 Duplicaten vervangen door hardlinks
modal-hardlink-duplicates-info = Totaal aantal te verwerken bestanden: { $count }. Cumulatieve virtual grootte: { $size }
modal-hardlink-duplicates-warning = Dit verwijdert de geselecteerde duplicaatbestanden en vervangt ze door hardlinks op bestandssysteemniveau die naar het resterende originele bestand in elke groep verwijzen. Hierdoor blijven bestanden visueel behouden terwijl fysieke opslagruimte wordt vrijgemaakt.
modal-hardlink-duplicates-checkbox = Ik bevestig dat ik geselecteerde bestanden wil vervangen door hardlinks.
modal-hardlink-duplicates-confirm = 🔗 Ja, vervangen door hardlinks

modal-softlink-duplicates-title = 🔗 DUPLICATEN VERVANGEN DOOR SOFTLINKS
modal-softlink-duplicates-header = 🔗 Duplicaten vervangen door softlinks
modal-softlink-duplicates-info = Totaal aantal te verwerken bestanden: { $count }. Cumulatieve virtuele grootte: { $size }
modal-softlink-duplicates-warning = Dit verwijdert de geselecteerde duplicaatbestanden en vervangt ze door softlinks (symbolische koppelingen) op bestandssysteemniveau die naar het resterende originele bestand in elke groep verwijzen. Hierdoor blijven bestanden visueel behouden terwijl fysieke opslagruimte wordt vrijgemaakt.
modal-softlink-duplicates-checkbox = Ik bevestig dat ik geselecteerde bestanden wil vervangen door softlinks.
modal-softlink-duplicates-confirm = 🔗 Ja, vervangen door softlinks

# Path Does Not Exist Modal
modal-path-not-exist-title = ❌ Pad bestaat niet!
modal-path-not-exist-msg = Fout: Het pad dat u probeert te verwijderen bestaat niet op de schijf.
modal-close-btn = Sluiten
modal-details-label = Details: 
modal-cancel-btn = Annuleren

# Elevation Recommended Modal
modal-elevation-title = ⚠ Uitvoering met verhoogde rechten aanbevolen
modal-elevation-desc = eDirStat wordt standaard uitgevoerd met normale gebruikersrechten. Windows beperkt echter de toegang tot fysieke schijf-handles strikt tot administrator-accounts.
modal-elevation-mft-disabled = Windows NTFS MFT-stuurprogramma uitgeschakeld
modal-elevation-mft-desc = Zonder administratorrechten kan de directe MFT-scanner niet worden geïnitialiseerd. De bestandsanalyse maakt gebruik van het standaard alternatieve stuurprogramma, wat de scanprestaties met wel factor 20 vermindert.
modal-elevation-relaunch-prompt = Wilt u de toepassing nu opnieuw opstarten met administratorrechten?
modal-elevation-continue-std = Doorgaan als standaardgebruiker
modal-elevation-relaunch-btn = 🛡 Opnieuw starten als administrator

# About Modal
modal-about-title = ℹ Over eDirStat
modal-about-author = Door: Cody Wyatt Neiman (xangelix) <neiman@cody.to>
modal-about-license-btn = 📜 Licentie (MIT)
modal-about-desc1 = Een krachtige tool voor schijfgebruiksanalyse en deduplicatie geschreven in Rust.
modal-about-desc2 = Met parallelle work-stealing mapdoorzoeking, gecomprimeerde momentopnames met zero-parsing lay-out deserialisatie, en responsieve, interactieve treemaps.
modal-about-desc3 = De geïntegreerde duplicatenzoeker voert een meerfasige cryptografische hashing-pipeline uit om duplicaatgroepen veilig te isoleren, terug te winnen ruimte te berekenen en rekening te houden met hardlinks op systeemniveau.
modal-about-licenses-btn = Open Source licenties bekijken
modal-about-version = v{ $version }

# How Deduplication Works Modal
modal-how-dedup-title = ℹ Hoe deduplicatie werkt
modal-how-dedup-desc1 = In plaats van de bytes van elk bestand rechtstreeks te vergelijken (wat trage, paarsgewijze O(N²)-scans vereist), maakt dit systeem gebruik van een sterk geoptimaliseerde 7-fasen pipeline om identieke inhoud veilig en efficiënt te identificeren.
modal-how-dedup-pipeline-title = De 7-fasen pipeline:
modal-how-dedup-why-title = Waarom is dit voldoende?
modal-how-dedup-why-desc1 = Dit meerfasige filter zorgt ervoor dat alleen bestanden met identieke grootte, prefix, middenpunt, suffix en verspreide blokstichproeven volledig worden gelezen. Ten slotte biedt het vergelijken van een 256-bits BLAKE3 cryptografische hash een beveiligingsprofiel dat vergelijkbaar is met beveiligde overdrachtsprotocollen van industriekwaliteit, waardoor trage, paarsgewijze byte-voor-byte vergelijkingen overbodig zijn.

# How Deduplication Works Steps
modal-how-dedup-step1-title = 1. Grootte partitioneren
modal-how-dedup-step1-desc = Bestanden worden gegroepeerd op hun exacte grootte in bytes. Elk bestand met een unieke grootte wordt onmiddellijk uitgesloten, waardoor schijf-I/O volledig wordt vermeden.
modal-how-dedup-step2-title = 2. Prefix-hashing
modal-how-dedup-step2-desc = De eerste 4KB van de resterende kandidaten worden gehasht. Dit filtert snel bestanden met verschillende headers of metadataformaten uit.
modal-how-dedup-step3-title = 3. Middenpunt-hashing
modal-how-dedup-step3-desc = Een blok van 4KB uit het midden van de resterende bestanden wordt gehasht om interne structurele verschillen te detecteren.
modal-how-dedup-step4-title = 4. Suffix-hashing
modal-how-dedup-step4-desc = De laatste 4KB aan gegevens wordt gehasht. Dit is zeer effectief bij het identificeren van verschillen in de staart van de bestanden of metadata.
modal-how-dedup-step5-title = 5. Multi-range hashing
modal-how-dedup-step5-desc = Grote bestanden (meer dan 100MB) ondergaan periodieke blokbemonstering over hun gehele lengte om de consistentie van de inhoud te controleren zonder het hele bestand te lezen.
modal-how-dedup-step6-title = 6. Volledige BLAKE3-hashing
modal-how-dedup-step6-desc = Voor resterende kandidaten wordt een volledige BLAKE3 cryptografische hash berekend. Vanwege de hoge botsingsresistentie van een 256-bits ruimte duiden overeenkomende hashes op een astronomische onwaarschijnlijkheid dat de bestanden verschillen, wat een zeer betrouwbaar bewijs van identiteit levert zonder paarsgewijze vergelijkingen.
modal-how-dedup-step7-title = 7. Tijdstempelvalidatie
modal-how-dedup-step7-desc = Vlak voor het weergeven of uitvoeren van een deduplicatie-actie controleert de toepassing de tijdstempels van de bestanden op de schijf om te beschermen tegen wijzigingen die hebben plaatsgevonden sinds het maken van de momentopname.

# Open Source Licenses Modal
modal-licenses-title = 📜 Open Source licenties
modal-licenses-tab-app = eDirStat (MIT)
modal-licenses-tab-deps = Externe bibliotheken
modal-licenses-app-desc = eDirStat is opensourcesoftware die wordt gedistribueerd onder de MIT-licentie:
modal-licenses-desc = De volgende externe bibliotheken en crates worden in deze toepassing gebruikt:
modal-licenses-copy-btn = 📋 Licentie kopiëren
modal-licenses-copy-all-btn = 📋 Licenties kopiëren

# Processing Modal
modal-processing-title = ⏳ Verwerken...
modal-processing-deletion = Bestanden en mappen verwijderen...
modal-processing-trash = Bestanden en mappen naar de prullenbak verplaatsen...
modal-processing-hardlink = Duplicaten vervangen door hardlinks...
modal-processing-softlink = Duplicaten vervangen door softlinks...

# Explorer Column Headers
explorer-hdr-name = Naam
explorer-hdr-percentage = Percentage
explorer-hdr-size = Grootte
explorer-hdr-items = Items
explorer-hdr-files = Bestanden
explorer-hdr-subdirs = Submappen
explorer-hdr-created = Gemaakt
explorer-hdr-modified = Gewijzigd

# Update Checker
update-checking = Controleren op updates...
update-available = Nieuwe versie { $version } beschikbaar!
update-up-to-date = U bent up-to-date
update-failed = Updatecontrole mislukt: { $error }

# Themes
theme = 🎨 Thema
theme-dark = Donker
theme-high-contrast = Hoog contrast
theme-light = Licht
theme-system = Systeem

# New Scan Options Modal
modal-scan-options-title = Nieuwe scanopties
modal-scan-options-header = Start een nieuwe scan
modal-scan-options-path-label = Te scannen map:
modal-scan-options-paste-tooltip = Plakken van klembord
modal-scan-options-browse-tooltip = Map zoeken...
modal-scan-options-scan-btn = Scannen
modal-scan-options-cancel-btn = Annuleren
modal-scan-options-same-filesystem = Scan beperken tot hetzelfde bestandssysteem/volume
modal-scan-options-drives-header = 💽 Opslagstations & volumes
modal-scan-options-refresh-tooltip = Opslagstations vernieuwen
modal-scan-options-root-system = Systeem-root
modal-scan-options-selected-badge = ✅ Geselecteerd
modal-scan-options-free-of = { $free } vrij van { $total }
modal-scan-options-subtitle = Selecteer een opslagvolume, snelle locatie of aangepaste map om te analyseren.
modal-scan-options-quick-access = 📍 Snelle toegang
modal-scan-options-path-hint = /pad/om/te/scannen
modal-scan-options-hint = ℹ Selecteer hierboven een schijf of voer een mappad in.
modal-scan-options-sandbox-auth = 🔒 Sandbox-toegang vereist — Klik op Scannen om toegang te verlenen
modal-scan-options-valid-dir = ✅ Geldige map — Klaar om te scannen
modal-scan-options-points-to-file = ⚠ Pad verwijst naar een bestand — selecteer een map.
modal-scan-options-dir-not-exist = ⚠ Map bestaat niet op het bestandssysteem.
quick-loc-home = 🏠 Persoonlijke map
quick-loc-documents = 📄 Documenten
quick-loc-downloads = 📥 Downloads
quick-loc-desktop = 🖥 Bureaublad
quick-loc-pictures = 🖼 Afbeeldingen
search-use-regex = Reguliere expressie gebruiken (Regex)
search-match-case = Hoofdlettergevoelig
dedup-pref-dir-hint = bijv. /home/user/Archive

file-menu-close = Scan sluiten
file-menu-quit = Afsluiten

badge-dataless-cloud = Cloud- / gegevensloos bestand
badge-symlink = Symbolische koppeling
badge-special-file = Speciaal bestand (Pijp / Socket / Apparaat)
badge-permission-denied = Toegang geweigerd

# Docker Disk Usage
vis-mode-docker = 📦 Docker
docker-desc = Schijfgebruik van de lokale Docker-installatie, rechtstreeks gelezen uit de gegevensmap op schijf — geen daemonverbinding vereist.
docker-no-install = Geen Docker-installatie gevonden op deze machine.
docker-env-roots-title = Gegevensmappen
docker-env-vmdisks-title = Virtuele-machineschijven
docker-env-socket = Daemon-socket:
docker-env-roots-header = Data-roots ({ $count })
docker-env-vmdisks-header = Virtuele machinedisks ({ $count })
docker-kind-overlay2 = overlay2
docker-kind-containerd = containerd (image-opslag)
docker-kind-unknown = onbekende indeling
docker-kind-overlay = overlay
docker-kind-aufs = aufs
docker-kind-btrfs = btrfs
docker-kind-zfs = zfs
docker-kind-devicemapper = devicemapper
docker-kind-vfs = vfs
docker-kind-windowsfilter = windowsfilter
docker-scope-system = systeem
docker-scope-rootless = rootless
docker-readable = ✅ leesbaar
docker-not-readable = ❌ niet leesbaar
docker-vm-size = { $apparent } schijnbaar, { $allocated } toegewezen op schijf
docker-vm-note = 💽 Docker Desktop bewaart alle gegevens in de VM-schijf hierboven; de inhoud kan niet vanaf de host worden toegewezen.
docker-needs-elevated = ⚠ Er is een Docker-gegevensmap gevonden maar deze is niet leesbaar. Start eDirStat met verhoogde rechten (sudo of admin) om deze te analyseren.
docker-unsupported-layout = Deze Docker-gegevensmap gebruikt een opslagindeling die eDirStat nog niet kan analyseren (voorlopig alleen overlay2).
docker-analyze = ⚡ Analyseren
docker-analyzing = Docker-gegevensmap wordt geanalyseerd...
docker-error = Docker-inventarisatie mislukt: { $error }
docker-lbl-images = Imagegegevens
docker-lbl-shared = Gedeelde lagen
docker-lbl-unique = Unieke imagegegevens
docker-lbl-containers = Container-RW
docker-lbl-volumes = Volumes
docker-lbl-build-cache = Build Cache
docker-lbl-logs = Containerlogboeken
docker-lbl-reclaimable = Terug te winnen
docker-section-images = Images
docker-section-containers = Containers
docker-section-volumes = Volumes
docker-hdr-id = ID
docker-hdr-shared = Gedeeld
docker-hdr-exclusive = Exclusief
docker-hdr-layers = Lagen
docker-hdr-rw = RW-grootte
docker-hdr-log = Loggrootte
docker-no-entries = Geen items.
docker-warnings-title = ⚠ Waarschuwingen
docker-warn-large-log = Container '{ $container }' heeft een groot logboekbestand ({ $size }).
docker-warn-unref-layer = Laag { $cache_id } wordt door geen enkele image gerefereerd ({ $size } terug te winnen).
docker-warn-root-unreadable = Gegevensmap { $path } is niet leesbaar (verhoogde rechten vereist).
docker-warn-metadata = Metadata-probleem: { $detail }
docker-warn-containerd-partial = De containerd-imagestore is in gebruik: images en lagen kunnen niet vanaf schijf worden toegewezen (Docker API-ondersteuning is gepland); deze inventarisatie dekt alleen containers, logs, volumes en buildcache.
docker-source-disk = schijfscan
docker-source-partial = schijfscan (gedeeltelijk)
docker-source-api = Docker-API
docker-collected-at = Verzameld op { $time }
docker-refresh = 🔄 Vernieuwen
docker-no-snapshot-data = Deze snapshot bevat geen Docker-gegevens.
docker-sandbox-unavailable = Live Docker-integratie is niet beschikbaar in de App Store-versie van eDirStat, maar snapshots die op andere machines zijn verzameld, kunnen hier wel worden bekeken.
docker-delete = Verwijderen
docker-delete-title = Docker-image verwijderen
docker-delete-confirm = De Docker-image { $name } ({ $size }) via de Docker-daemon verwijderen?
docker-delete-warning = Dit haalt de tag weg en verwijdert de image via de Docker-daemon. Deze actie kan niet ongedaan worden gemaakt; lagen die nog door andere images worden gebruikt, blijven behouden.
docker-delete-force = Verwijdering forceren
docker-delete-force-hover = Verwijder de image ook als containers ernaar verwijzen (de force-vlag van de daemon).
docker-deleting = Image wordt verwijderd...
docker-delete-done = Image { $name } verwijderd: { $untagged } tag(s) weggehaald, { $deleted } lagen verwijderd.
docker-delete-failed = De image kon niet worden verwijderd: { $error }
docker-delete-container = Container verwijderen
docker-delete-volume = Volume verwijderen
docker-delete-container-confirm = De container { $name } (beschrijfbare laag { $size }, log { $extra }) via de Docker-daemon verwijderen?
docker-delete-volume-confirm = Het volume { $name } ({ $size }) via de Docker-daemon verwijderen?
docker-delete-container-warning = Dit verwijdert de container permanent via de Docker-daemon. Deze actie kan niet ongedaan worden gemaakt.
docker-delete-volume-warning = Dit verwijdert het volume en de bijbehorende gegevens permanent via de Docker-daemon. Deze actie kan niet ongedaan worden gemaakt.
docker-delete-container-force-hover = Verwijder de container ook als hij nog draait (de force-vlag van de daemon).
docker-delete-volume-force-hover = Verwijder het volume ook als containers het gebruiken (de force-vlag van de daemon).
docker-deleting-container = Container wordt verwijderd...
docker-deleting-volume = Volume wordt verwijderd...
docker-delete-container-done = Container { $name } verwijderd.
docker-delete-volume-done = Volume { $name } verwijderd.
docker-delete-container-failed = De container kon niet worden verwijderd: { $error }
docker-delete-volume-failed = Het volume kon niet worden verwijderd: { $error }
docker-hdr-created = Aangemaakt
docker-hdr-refs = Refs
docker-delete-title-multi = Docker-images verwijderen
docker-delete-container-multi = Containers verwijderen
docker-delete-volume-multi = Volumes verwijderen
docker-delete-confirm-multi = { $count } images ({ $size } totaal) via de Docker-daemon verwijderen?
docker-delete-container-confirm-multi = { $count } containers (beschrijfbare laag { $size }, log { $extra } totaal) via de Docker-daemon verwijderen?
docker-delete-volume-confirm-multi = { $count } volumes ({ $size } totaal) via de Docker-daemon verwijderen?
docker-delete-more = ... en { $count } andere
docker-delete-done-multi = { $count } images verwijderd: { $untagged } tag(s) weggehaald, { $deleted } lagen verwijderd.
docker-delete-container-done-multi = { $count } containers verwijderd.
docker-delete-volume-done-multi = { $count } volumes verwijderd.
docker-delete-partial-multi = { $succeeded } van { $count } verwijderd, { $failed } mislukt. Eerste fout: { $error }
badge-docker = Docker-gegevensmap
badge-docker-vm = Docker-virtuele schijf
badge-docker-area = Docker-{ $area }-opslag

# Cleanup
vis-mode-cleanup = 🧹 Opruimen
cleanup-desc = Bekende mappen in deze scan waarvan de ruimte terug te winnen is: buildbestanden en caches die je naar de prullenbak kunt verplaatsen, en systeemcaches die je beter met hun eigen hulpmiddelen opruimt.
cleanup-summary = Locaties: { $count }, { $size } vrij te maken
cleanup-regenerable-total = { $size } direct terug te winnen
cleanup-tool-total = { $size } beter met systeemhulpmiddelen
cleanup-tier-regenerable = Opnieuw te maken
cleanup-tier-tool = Systeemhulpmiddel
cleanup-empty = Geen bekende opruimdoelen in deze scan.
cleanup-analyzing = Scan wordt doorzocht op opruimdoelen...
cleanup-run-command = Uitvoeren in een terminal:
cleanup-copy = Kopiëren
cleanup-copied = Opdracht naar het klembord gekopieerd.
cleanup-age-days = Dagen: { $days }
cleanup-age-fresh = Recent
cleanup-toast = 🗑 { $size } terug te winnen ruimte gevonden — open het tabblad Opruimen om te bekijken.
cleanup-hdr-tier = Soort
cleanup-hdr-title = Wat
cleanup-hdr-path = Locatie
cleanup-hdr-age = Leeftijd
cleanup-hdr-action = Actie

# Messages, plots, and what the cleanup tab finds
toast-snapshot-loaded = Snapshot geladen: { $name }
toast-snapshot-saved = Snapshot opgeslagen: { $name }
toast-snapshot-load-failed = Snapshot laden mislukt: { $error }
toast-snapshot-save-failed = Snapshot opslaan mislukt: { $error }
toast-trashed = Naar prullenbak verplaatst: { $count }
toast-trash-failed = Niet naar prullenbak verplaatst: { $count }
toast-deleted = Permanent verwijderd: { $count }
toast-delete-failed = Niet verwijderd: { $count }
toast-hardlinked = Vervangen door hardlinks: { $count }
toast-softlinked = Vervangen door softlinks: { $count }
toast-link-failed = Niet vervangen door links: { $count }
toast-permission-denied = Toegang geweigerd: { $count }. Probeer het met verhoogde rechten.
file-dialog-all = Alle bestanden
file-dialog-compressed = Gecomprimeerde snapshot
file-dialog-plain = Ongecomprimeerde snapshot
modal-about-privacy = Privacybeleid
extensions-none = (geen extensie)
plot-no-files = Geen bestandsgegevens om weer te geven.
plot-folder-empty = De geselecteerde map bevat niets om weer te geven.
plot-folder = Map: { $name }
plot-other = Overig
plot-axis-children = Inhoud van de map
plot-axis-cumulative = Cumulatieve grootte
plot-waste-no-scan = Nog geen gegevens over duplicaten. Voer eerst een scan uit in de Duplicatenzoeker.
plot-waste-none = Hier verspillen geen duplicaten ruimte.
plot-waste-total = Totale verspilde ruimte:
plot-axis-extension = Bestandsextensie
plot-axis-wasted = Verspilde ruimte
plot-box-too-few = Geen extensie heeft genoeg bestanden voor een boxplot.
plot-axis-top-extensions = Meest voorkomende extensies
plot-axis-size = Bestandsgrootte
plot-axis-size-range = Bereik van bestandsgrootte
plot-axis-count = Aantal bestanden
plot-axis-age = Dagen sinds laatste wijziging
plot-axis-space = Schijfruimte
plot-axis-modified = Gewijzigde bestanden
plot-time-empty = Geen wijzigingstijden om weer te geven.
plot-time-hint = Beide tijdlijnen zoomen en scrollen samen.
plot-top-files = 5.000 grootste bestanden
cleanup-what-cache = { $name }-cache
cleanup-what-rust = Rust-buildbestanden
cleanup-what-node = Node.js-pakketten
cleanup-what-venv = Virtuele Python-omgeving
cleanup-what-thumbnails = Miniaturen
cleanup-what-journal = systemd-journaal
cleanup-hint-command = Te herstellen met `{ $command }`.
cleanup-hint-download = Wordt opnieuw gedownload wanneer nodig.
cleanup-hint-rebuild = Wordt opnieuw gemaakt wanneer nodig.
cleanup-hint-venv = Opnieuw te maken uit de vereisten van het project.
cleanup-hint-packages = Verwijdert pakketten die niet meer geïnstalleerd zijn.
cleanup-hint-journal = Bewaart de laatste 100 MB.

# --- The bars around the explorer and the treemap ---
filter-hint = Bestanden en mappen filteren
color-by = Kleur op
color-by-type = Type
color-by-age = Leeftijd
color-by-folder = Map
extensions-other = Al het andere
details-bytes = { $count } bytes
details-share = { $share } van deze scan
status-selected = { $size } geselecteerd
age-month = Minder dan een maand
age-half-year = 1–6 maanden
age-year = 6–12 maanden
age-two-years = 1–2 jaar
age-older = Meer dan 2 jaar
age-unknown = Geen datum
