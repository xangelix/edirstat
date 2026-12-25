# Menu Bar Dropdowns
file = Ficheiro
view = Ver
help = Ajuda

# Menu Bar Actions
new-scan = 🔍 Nova análise
save-snapshot = 💾 Guardar captura instantânea
load-snapshot = 📂 Carregar captura instantânea

# Menu Bar Status
idle = Inativo

# View Menu Options
monospace-paths = 🅰 Caminhos monoespaçados
highlight-duplicates = ✨ Destacar duplicados
treemap-borders = 🔳 Bordas do mapa de árvore
treemap-style =  Estilo do mapa de árvore
treemap-classic = Clássico
treemap-style-flat = Plano
treemap-style-vertical = Gradiente vertical
treemap-style-offset-vertical = Gradiente vertical deslocado
treemap-style-diagonal = Gradiente diagonal
treemap-style-cushion = Sombreamento almofada
deletion-confirmation = 🗑 Confirmação de eliminação
trash-confirmation = ♻ Confirmação de lixo
time-format = 🕒 Formato da hora
size-metric = 💽 Tamanhos
size-on-disk = Tamanho no disco
size-logical = Tamanho lógico
language = 💬 Idioma
layout-mode = Modo de esquema:
classic-layout = Esquema clássico
windirstat-layout = Esquema WinDirStat
vis-mode-treemap = 🔲 Mapa de árvore
vis-mode-plots = 📊 Gráficos
select-plot-label = Selecionar gráfico:
vis-mode-deduplicator = 👥 Localizador de duplicados

# Panel Toggles
toggle-left-panel = { $collapsed ->
    [true] ▶ Mostrar painel esquerdo
   *[false] ◀ Ocultar painel esquerdo
}

toggle-right-panel = { $collapsed ->
    [true] { $is_classic ->
        [true] ◀ Mostrar painel direito
       *[false] ▶ Mostrar painel de extensões
    }
   *[false] { $is_classic ->
        [true] ▶ Ocultar painel direito
       *[false] ◀ Ocultar painel de extensões
    }
}

collapse-all = ⏏ Contraer tudo
about = ℹ Acerca de
web-not-available = Funcionalidade não disponível na versão web

# Status Indicators
scanning-disk = A analisar disco...
scan-complete = ✓ Análise concluída
scan-cancelled = Análise cancelada
worker-threads = ⚡ { $count } Threads de trabalho
worker-threads-hover = O número de núcleos de CPU paralelos com roubo de trabalho (work-stealing) alocados para o percurso do diretório.

# Stats Panel (Bottom)
directories-count = Diretórios: { $count }
files-count = Ficheiros: { $count }
total-size = { $size }
elapsed-time = Tempo: { $time }
scan-speed = Velocidade: { $speed }/s

# Selection Info

# Plot Types
plot-size-distribution = 📊 Distribuição do tamanho do ficheiro
plot-age-size = 🌌 Idade do ficheiro vs. Tamanho do ficheiro
plot-dir-composition = 🍰 Composição do diretório
plot-extension-boxplot = 📦 Tamanho do ficheiro por extensão
plot-temporal-timeline = ⏱ Linhas temporais associadas
plot-deduplicator-waste = 👥 Espaço duplicado desperdiçado por extensão

# --- Deduplicator Strings ---
dedup-desc = Encontre e remova com segurança ficheiros idênticos byte a byte utilizando hashes criptográficos BLAKE3 seguros.
dedup-how-it-works = ℹ Como funciona
dedup-min-size = Tamanho mín. do ficheiro:
dedup-ignore-system = Ignorar ficheiros do sistema
dedup-ignore-hidden = Ignorar ficheiros ocultos
dedup-start-scan = ⚡ Iniciar análise de duplicados
dedup-scan-first = Analise primeiro um diretório.
dedup-cancelled-msg = A análise foi cancelada. Inicie uma nova análise para encontrar duplicados.
dedup-analyzing = A analisar ficheiros...
dedup-no-duplicates = Não foram encontrados grupos de duplicados. Tente reduzir o tamanho mínimo do ficheiro ou analisar uma pasta diferente.
no-permission = Sem permissão
hardlink-badge = Link físico
dedup-select-items = 🎯 Selecionar itens...
dedup-select-all-but-oldest = 🎯 Todos exceto o mais antigo
dedup-select-all-but-newest = 🎯 Todos exceto o mais recente
dedup-select-all-but-shortest = 🎯 Todos exceto o caminho mais curto
dedup-select-all-but-rootmost = 🎯 Todos exceto o mais próximo da raiz
dedup-select-all-but-longest = 🎯 Todos exceto o caminho mais longo
dedup-pref-dir-pattern = Padrão de diretório preferido:
dedup-select-all-but-pref = 🎯 Todos exceto o diretório preferido
dedup-clear-selection = ❌ Limpar seleção
dedup-link-menu = 🔗 Associar... ({ $count } ficheiros)
dedup-link-menu-disabled = 🔗 Associar... (0 ficheiros)
dedup-link-hardlinks = 🔗 Substituir selecionados por links físicos
dedup-link-softlinks = 🔗 Substituir selecionados por links simbólicos
dedup-remove-menu = 🗑 Remover... ({ $count } ficheiros, { $size })
dedup-remove-menu-disabled = 🗑 Remover... (0 ficheiros)
dedup-remove-trash = ♻ Mover selecionados para o lixo
dedup-remove-delete = 🗑 Eliminar permanentemente os ficheiros selecionados
dedup-warning-title = ⚠ AVISO DE PERDA DE DADOS
dedup-warning-desc = { $count ->
    [one] A eliminar todas as versões de 1 ficheiro
   *[other] A eliminar todas as versões de { $count } ficheiros
}
dedup-warning-no-original = Não restará nenhuma cópia original:
dedup-warning-details = Selecionou tanto o ficheiro original como todas as cópias duplicadas dos ficheiros listados abaixo. A eliminação dos mesmos resultará provavelmente em perda permanente de dados:
dedup-cancel-hover = Clique para cancelar a análise
scan-cancel-hover = Clique para cancelar a análise
dedup-current-label = Atual
dedup-phase1-size = Fase 1/7: A agrupar ficheiros por tamanho...
dedup-phase1-filter = Fase 1/7: A filtrar exclusões nos candidatos duplicados...
dedup-phase2-prefix = Fase 2/7: Hashing de prefixos de ficheiro (primeiros 4KB)...
dedup-phase3-midpoint = Fase 3/7: Hashing de pontos médios de ficheiro...
dedup-phase4-suffix = Fase 4/7: Hashing de sufixos de ficheiro...
dedup-phase5-multirange = Fase 5/7: Hashing multi-intervalo para ficheiros grandes...
dedup-phase6-full = Fase 6/7: Hashing BLAKE3 completo dos candidatos restantes...
dedup-phase7-validation = Fase 7/7: Validação final dos carimbos de data/hora...
dedup-phase-finished = Concluído em { $duration }! Encontrados { $count } grupos de duplicados. Potencial espaço recuperável: { $space }
dedup-scan-cancelled-with-error = A análise foi cancelada: { $error }

# Deduplicator Table Headers
dedup-hdr-filename = Nome do ficheiro
dedup-hdr-directory = Diretório pai
dedup-hdr-size = Tamanho
dedup-hdr-reclaimable = Recuperável
dedup-hdr-created = Criado
dedup-hdr-modified = Modificado
dedup-copies-selected = ({ $count ->
    [one] 1 cópia selecionada
   *[other] { $count } cópias selecionadas
})

# --- Explorer Details Panel ---
explorer-deselect-hover = Desmarcar itens
explorer-selected-items-count = { $count ->
    [one] 1 item selecionado
   *[other] { $count } itens selecionados
}
explorer-actions-title = Ações
explorer-actions-operations = Operações:
explorer-action-refresh-hover = Atualizar todas as subárvores de diretórios selecionadas
explorer-grid-type = Tipo:
explorer-grid-size = Tamanho:
explorer-grid-items = Itens:
explorer-grid-files = Ficheiros:
explorer-grid-subdirs = Subdiretórios:
explorer-grid-user = Utilizador:
explorer-grid-group = Grupo:
explorer-grid-permissions = Permissões:
explorer-grid-path = Caminho completo:

# Explorer Type Names
type-symlink = Link simbólico
type-directory = Diretório
type-file = Ficheiro

# Explorer Actions
explorer-action-copy-path = 📋 Copiar caminho
explorer-action-open-file = 📄 Abrir ficheiro
explorer-action-open-manager = 🗁 Abrir gestor
explorer-action-refresh-subtree = 🔄 Atualizar subárvore
explorer-action-move-trash = ♻ Mover para o lixo
explorer-action-delete-permanently = 🗑 Eliminar permanentemente
explorer-action-refresh-directory = 🔄 Atualizar diretório

# Explorer Empty State
explorer-empty-state = Clique em 'Nova análise' para explorar a utilização do disco.
explorer-no-matches = Nenhum nome corresponde a “{ $query }”.
choose-an-option = Escolha uma opção
load-demo = 👁 Carregar snapshot de demonstração
placeholder-treemap = O sistema de ficheiros analisado será visualizado como um mapa de árvore aqui.
placeholder-plots = O sistema de ficheiros analisado será traçado aqui.

# Treemap Zoom & Navigation
zoom-up = ⏶ Subir
zoom-reset = ❌ Redefinir
zoom-to-dir = 🔍 Focar no Treemap
zoom-up-level = ⏶ Subir um nível
zoom-empty-dir = O diretório está vazio

# --- Extensions Panel ---
extensions-header = Extensões
extensions-empty = Nenhuma estatística recolhida ainda.
extensions-hover-files = Ficheiros: { $count }

# --- Operations (Context Actions) ---
op-up-one-level = Subir um nível
op-zoom-treemap = Focar no Treemap
op-refresh-entire-scan = Atualizar análise completa
op-refresh-directory = Atualizar diretório
op-scan-folder = Analisar este diretório
op-open-file = Abrir ficheiro
op-open-file-manager = Abrir no gestor de ficheiros
op-open-terminal = Abrir terminal aqui
op-copy-path = Copiar caminho
op-copy-name = Copiar nome
op-move-trash = Mover para o lixo
op-permanently-delete = Eliminar permanentemente
operation-one = Selecione primeiro um único item
operation-at-least-one = Selecione primeiro pelo menos um item

# Toast Notifications
toast-already-root = Já se encontra no nível raiz
toast-navigated-up = Navegou um nível acima
toast-zoomed-treemap = Treemap focado no diretório
toast-refreshing-scan = A atualizar toda a análise...
toast-refreshing-dir = A atualizar o(s) diretório(s) selecionado(s)...
toast-opened-file = Aberto: { $path }
toast-failed-open-file = Falha ao abrir o ficheiro: { $error }
toast-opened-manager = Aberto no gestor de ficheiros: { $path }
toast-failed-open-manager = Falha ao abrir no gestor de ficheiros: { $error }
toast-opened-terminal = Terminal aberto em: { $path }
toast-failed-open-terminal = Falha ao abrir o terminal: { $error }
toast-copied-paths = { $count ->
    [one] 1 caminho copiado para a área de transferência
   *[other] { $count } caminhos copiados para a área de transferência
}
toast-copied-names = { $count ->
    [one] 1 nome copiado para a área de transferência
   *[other] { $count } nomes copiados para a área de transferência
}

# --- Modals ---
modal-remember-confirmation = Lembrar a confirmação para todos os futuros ficheiros e diretórios
modal-process-multiple = Está prestes a processar { $count } ficheiros/itens:
modal-process-single = Está prestes a processar o seguinte caminho:
# Confirm Deletion/Trash/Link Modals
modal-delete-title = ⚠ AVISO DE ELIMINAÇÃO PERMANENTE
modal-delete-header = ⚠ Aviso de eliminação permanente!
modal-delete-info = Tamanho total: { $size }
modal-delete-warning = Esta é uma eliminação recursiva. Todos os ficheiros, pastas e subdiretórios sob o(s) caminho(s) selecionado(s) serão permanentemente eliminados e não poderão ser recuperados (ignorando a reciclagem/lixo).
modal-delete-checkbox = Compreendo que os ficheiros serão eliminados permanentemente e não poderão ser recuperados.
modal-delete-confirm = 🗑 Sim, eliminar permanentemente

modal-trash-title = ♻ MOVER PARA O LIXO
modal-trash-header = ♻ Mover para o lixo
modal-trash-info = Tamanho total: { $size }
modal-trash-warning = Isto moverá o(s) caminho(s) selecionado(s) e todos os seus conteúdos para a reciclagem/lixo do sistema, de onde poderão ser recuperados ou eliminados permanentemente mais tarde.
modal-trash-checkbox = Confirmo que pretendo mover isto para o lixo.
modal-trash-confirm = ♻ Sim, mover para o lixo

modal-delete-duplicates-title = ⚠ AVISO DE DEDUPLICAÇÃO PERMANENTE
modal-delete-duplicates-header = ⚠ Aviso de eliminação permanente de duplicados!
modal-delete-duplicates-info = Total de espaço a recuperar: { $size }
modal-delete-duplicates-warning = Todos os ficheiros selecionados serão permanentemente eliminados e não poderão ser recuperados (ignorando a reciclagem/lixo).
modal-delete-duplicates-checkbox = Compreendo que os ficheiros serão eliminados permanentemente e não poderão ser recuperados.
modal-delete-duplicates-confirm = 🗑 Sim, eliminar ficheiros selecionados permanentemente

modal-trash-duplicates-title = ♻ MOVER DUPLICADOS PARA O LIXO
modal-trash-duplicates-header = ♻ Mover duplicados para o lixo
modal-trash-duplicates-info = Total de espaço a recuperar: { $size }
modal-trash-duplicates-warning = Todos os ficheiros selecionados serão movidos para a reciclagem/lixo.
modal-trash-duplicates-checkbox = Confirmo que pretendo mover estes ficheiros para o lixo.
modal-trash-duplicates-confirm = ♻ Sim, mover ficheiros selecionados para o lixo

modal-hardlink-duplicates-title = 🔗 SUBSTITUIR DUPLICADOS POR LINKS FÍSICOS
modal-hardlink-duplicates-header = 🔗 Substituir duplicados por links físicos
modal-hardlink-duplicates-info = Total de ficheiros a processar: { $count }. Tamanho virtual acumulado: { $size }
modal-hardlink-duplicates-warning = Isto eliminará os ficheiros duplicados selecionados e substitui-los-á por links físicos no sistema de ficheiros que apontam para o ficheiro original restante em cada grupo. Isto preserva os ficheiros visualmente, enquanto liberta espaço de armazenamento físico real.
modal-hardlink-duplicates-checkbox = Confirmo que pretendo substituir os ficheiros selecionados por links físicos.
modal-hardlink-duplicates-confirm = 🔗 Sim, substituir por links físicos

modal-softlink-duplicates-title = 🔗 SUBSTITUIR DUPLICADOS POR LINKS SIMBÓLICOS
modal-softlink-duplicates-header = 🔗 Substituir duplicados por links simbólicos
modal-softlink-duplicates-info = Total de ficheiros a processar: { $count }. Tamanho virtual acumulado: { $size }
modal-softlink-duplicates-warning = Isto eliminará os ficheiros duplicados selecionados e substitui-los-á por links simbólicos (softlinks) no sistema de ficheiros que apontam para o ficheiro original restante em cada grupo. Isto preserva os ficheiros visualmente, enquanto liberta espaço de armazenamento físico real.
modal-softlink-duplicates-checkbox = Confirmo que pretendo substituir os ficheiros selecionados por links simbólicos.
modal-softlink-duplicates-confirm = 🔗 Sim, substituir por links simbólicos

# Path Does Not Exist Modal
modal-path-not-exist-title = ❌ O caminho não existe!
modal-path-not-exist-msg = Erro: O caminho que está a tentar eliminar não existe no disco.
modal-close-btn = Fechar
modal-details-label = Detalhes: 
modal-cancel-btn = Cancelar

# Elevation Recommended Modal
modal-elevation-title = ⚠ Privilégios recomendados
modal-elevation-desc = O eDirStat é executado com privilégios normais de utilizador por omissão. No entanto, o Windows restringe estritamente o acesso ao identificador físico de disco a contas de administrador.
modal-elevation-mft-disabled = Controlador NTFS MFT do Windows desativado
modal-elevation-mft-desc = digitalizador direto de MFT não pode ser inicializado. A análise de ficheiros utilizará o controlador alternativo de percurso padrão, reduzindo o desempenho da análise até 20x.
modal-elevation-relaunch-prompt = Pretende reiniciar a aplicação com privilégios de administrador agora?
modal-elevation-continue-std = Continuar como utilizador padrão
modal-elevation-relaunch-btn = 🛡 Reiniciar como administrador

# About Modal
modal-about-title = ℹ Acerca do eDirStat
modal-about-author = Por: Cody Wyatt Neiman (xangelix) <neiman@cody.to>
modal-about-license-btn = 📜 Licença (MIT)
modal-about-desc1 = Uma ferramenta de análise de espaço em disco e deduplicação de alto desempenho escrita em Rust.
modal-about-desc2 = Inclui percurso paralelo de diretórios por roubo de trabalho, capturas comprimidas sem análise para a desserialização do esquema, e mapas de árvore interativos e fluidos.
modal-about-desc3 = O digitalizador direto de MFT digitaliza o volume directamente sem ler o directório, e o deduplicador integrado corre hashes criptográficos BLAKE3 para calcular o espaço duplicado.
modal-about-licenses-btn = Ver licenças open source
modal-about-version = v{ $version }

# How Deduplication Works Modal
modal-how-dedup-title = ℹ Como funciona a deduplicação
modal-how-dedup-desc1 = Em vez de comparar diretamente os bytes de cada ficheiro (o que exigiria análises lentas O(N²) em pares), este sistema utiliza um pipeline otimizado de 7 etapas para identificar conteúdo idêntico de forma segura e eficiente.
modal-how-dedup-pipeline-title = O pipeline de 7 etapas:
modal-how-dedup-why-title = Por que razão é suficiente?
modal-how-dedup-why-desc1 = Este filtro multi-etapas garante que apenas ficheiros com tamanho, prefixo, ponto médio, sufixo e amostras de blocos distribuídos idênticos sejam lidos na totalidade. Por fim, a comparação de um hash criptográfico BLAKE3 de 256 bits oferece um perfil de segurança ao nível dos protocolos de transferência seguros da indústria, eliminando a necessidade de análises lentas byte a byte em pares.

# How Deduplication Works Steps
modal-how-dedup-step1-title = 1. Partição por tamanho
modal-how-dedup-step1-desc = Os ficheiros são agrupados pelo seu tamanho exato em bytes. Qualquer ficheiro com tamanho único é descartado de imediato, evitando totalmente acessos de E/S ao disco.
modal-how-dedup-step2-title = 2. Hashing de prefixo
modal-how-dedup-step2-desc = Os primeiros 4KB dos candidatos restantes são geocodificados (hashed). Isto filtra rapidamente ficheiros com diferentes cabeçalhos ou formatos de metadados.
modal-how-dedup-step3-title = 3. Hashing de ponto médio
modal-how-dedup-step3-desc = Um bloco de 4KB do centro dos ficheiros restantes é geocodificado, detetando diferenças estruturais internas.
modal-how-dedup-step4-title = 4. Hashing de sufixo
modal-how-dedup-step4-desc = Os últimos 4KB de dados são geocodificados. Isto é muito eficaz na identificação de diferenças no conteúdo final ou metadatos.
modal-how-dedup-step5-title = 5. Hashing de multi-intervalo
modal-how-dedup-step5-desc = Os ficheiros grandes (com mais de 100MB) são submetidos a amostragem periódica de blocos ao longo de todo o seu comprimento para verificar a consistência do conteúdo sem ler o ficheiro na totalidade.
modal-how-dedup-step6-title = 6. Hashing BLAKE3 completo
modal-how-dedup-step6-desc = Para os candidatos restantes, é calculado um hash criptográfico BLAKE3 completo. Devido à elevada resistência a colisões de um espaço de 256 bits, hashes correspondentes indicam uma improbabilidade astronómica de os ficheiros diferirem, fornecendo uma prova de identidade muito fiável sem necessidade de comparações em pares.
modal-how-dedup-step7-title = 7. Validação de marca temporal
modal-how-dedup-step7-desc = Imediatamente antes de mostrar ou executar qualquer ação de deduplicação, a aplicação valida as marcas temporais dos ficheiros no disco para se proteger de alterações ocorridas desde a geração da captura instantânea.

# Open Source Licenses Modal
modal-licenses-title = 📜 Licenças Open Source
modal-licenses-tab-app = eDirStat (MIT)
modal-licenses-tab-deps = Bibliotecas de terceiros
modal-licenses-app-desc = eDirStat é software de código aberto distribuído sob a Licença MIT:
modal-licenses-desc = As seguintes bibliotecas e crates de terceiros são utilizadas nesta aplicação:
modal-licenses-copy-btn = 📋 Copiar licença
modal-licenses-copy-all-btn = 📋 Copiar licenças

# Processing Modal
modal-processing-title = ⏳ Processando...
modal-processing-deletion = Eliminando ficheiros e diretórios...
modal-processing-trash = A mover ficheiros e diretórios para a reciclagem...
modal-processing-hardlink = A substituir duplicados por atalhos rígidos (hardlinks)...
modal-processing-softlink = A substituir duplicados por atalhos simbólicos (softlinks)...

# Explorer Column Headers
explorer-hdr-name = Nome
explorer-hdr-percentage = Percentagem
explorer-hdr-size = Tamanho
explorer-hdr-items = Itens
explorer-hdr-files = Ficheiros
explorer-hdr-subdirs = Subdir.
explorer-hdr-created = Criado
explorer-hdr-modified = Modificado

# Update Checker
update-checking = A procurar atualizações...
update-available = Nova versão { $version } disponível!
update-up-to-date = Já se encontra atualizado
update-failed = Falha ao procurar updates: { $error }

# Themes
theme = 🎨 Tema
theme-dark = Escuro
theme-high-contrast = Alto Contraste
theme-light = Claro
theme-system = Sistema

# New Scan Options Modal
modal-scan-options-title = Opções de nova análise
modal-scan-options-header = Iniciar nova análise
modal-scan-options-path-label = Caminho da pasta a analisar:
modal-scan-options-paste-tooltip = Colar da área de transferência
modal-scan-options-browse-tooltip = Procurar pasta...
modal-scan-options-scan-btn = Analisar
modal-scan-options-cancel-btn = Cancelar
modal-scan-options-same-filesystem = Limitar a análise ao mesmo sistema de ficheiros/volume
modal-scan-options-drives-header = 💽 Unidades de armazenamento e volumes
modal-scan-options-refresh-tooltip = Atualizar unidades de armazenamento
modal-scan-options-root-system = Sistema raiz
modal-scan-options-selected-badge = ✅ Selecionado
modal-scan-options-free-of = { $free } livres de { $total }
modal-scan-options-subtitle = Selecione um volume de armazenamento, localização rápida ou diretório personalizado para analisar.
modal-scan-options-quick-access = 📍 Atalhos de acesso rápido
modal-scan-options-path-hint = /caminho/para/analisar
modal-scan-options-hint = ℹ Selecione uma unidade acima ou introduza o caminho de um diretório.
modal-scan-options-sandbox-auth = 🔒 Acesso Sandbox obrigatório — Clique em Analisar para conceder acesso
modal-scan-options-valid-dir = ✅ Diretório válido — Pronto para analisar
modal-scan-options-points-to-file = ⚠ O caminho aponta para um ficheiro — selecione uma pasta.
modal-scan-options-dir-not-exist = ⚠ O diretório não existe no sistema de ficheiros.
quick-loc-home = 🏠 Pasta pessoal
quick-loc-documents = 📄 Documentos
quick-loc-downloads = 📥 Transferências
quick-loc-desktop = 🖥 Ambiente de Trabalho
quick-loc-pictures = 🖼 Imagens
search-use-regex = Usar expressão regular (Regex)
search-match-case = Sensível a maiúsculas/minúsculas
dedup-pref-dir-hint = ex. /home/user/Archive

file-menu-close = Fechar análise
file-menu-quit = Sair

badge-dataless-cloud = Ficheiro na nuvem / sem dados locais
badge-symlink = Ligação simbólica
badge-special-file = Ficheiro especial (Pipe / Socket / Dispositivo)
badge-permission-denied = Acesso negado

# Docker Disk Usage
vis-mode-docker = 📦 Docker
docker-desc = Utilização de disco da instalação Docker local, lida diretamente do diretório de dados em disco — sem ligação ao daemon.
docker-no-install = Nenhuma instalação Docker detetada nesta máquina.
docker-env-roots-title = Diretórios de dados
docker-env-vmdisks-title = Discos da máquina virtual
docker-env-socket = Socket do daemon:
docker-env-roots-header = Raízes de dados ({ $count })
docker-env-vmdisks-header = Discos das máquinas virtuais ({ $count })
docker-kind-overlay2 = overlay2
docker-kind-containerd = containerd (armazenamento de imagens)
docker-kind-unknown = disposição desconhecida
docker-kind-overlay = overlay
docker-kind-aufs = aufs
docker-kind-btrfs = btrfs
docker-kind-zfs = zfs
docker-kind-devicemapper = devicemapper
docker-kind-vfs = vfs
docker-kind-windowsfilter = windowsfilter
docker-scope-system = sistema
docker-scope-rootless = rootless
docker-readable = ✅ legível
docker-not-readable = ❌ ilegível
docker-vm-size = { $apparent } aparentes, { $allocated } alocados em disco
docker-vm-note = 💽 O Docker Desktop guarda todos os dados dentro do disco da VM acima; o conteúdo não pode ser atribuído a partir do anfitrião.
docker-needs-elevated = ⚠ Foi encontrado um diretório de dados do Docker mas não é legível. Execute o eDirStat com privilégios elevados (sudo ou administrador) para o analisar.
docker-unsupported-layout = Esta raiz de dados do Docker usa um layout de armazenamento que o eDirStat ainda não consegue analisar (apenas overlay2 por enquanto).
docker-analyze = ⚡ Analisar
docker-analyzing = A analisar o diretório de dados do Docker...
docker-error = Falha ao inventariar o Docker: { $error }
docker-lbl-images = Dados de imagens
docker-lbl-shared = Camadas partilhadas
docker-lbl-unique = Dados de imagens únicos
docker-lbl-containers = RW dos contentores
docker-lbl-volumes = Volumes
docker-lbl-build-cache = Build Cache
docker-lbl-logs = Registos dos contentores
docker-lbl-reclaimable = Recuperável
docker-section-images = Imagens
docker-section-containers = Contentores
docker-section-volumes = Volumes
docker-hdr-id = ID
docker-hdr-shared = Partilhado
docker-hdr-exclusive = Exclusivo
docker-hdr-layers = Camadas
docker-hdr-rw = Tamanho RW
docker-hdr-log = Tamanho do registo
docker-no-entries = Sem entradas.
docker-warnings-title = ⚠ Avisos
docker-warn-large-log = O contentor '{ $container }' tem um ficheiro de registo grande ({ $size }).
docker-warn-unref-layer = A camada { $cache_id } não é referenciada por nenhuma imagem ({ $size } recuperáveis).
docker-warn-root-unreadable = O diretório de dados { $path } é ilegível (são necessários privilégios elevados).
docker-warn-metadata = Problema de metadados: { $detail }
docker-warn-containerd-partial = O armazenamento de imagens containerd está em uso: imagens e camadas não podem ser atribuídas a partir do disco (suporte à API do Docker planejado); este inventário cobre apenas contêineres, logs, volumes e cache de build.
docker-source-disk = análise do disco
docker-source-partial = análise do disco (parcial)
docker-source-api = API do Docker
docker-collected-at = Recolhido em { $time }
docker-refresh = 🔄 Atualizar
docker-no-snapshot-data = Este snapshot não contém dados do Docker.
docker-sandbox-unavailable = A integração com Docker ao vivo não está disponível na versão de eDirStat da App Store, mas snapshots coletados noutras máquinas podem continuar a ser revistos aqui.
docker-delete = Eliminar
docker-delete-title = Eliminar imagem Docker
docker-delete-confirm = Eliminar a imagem Docker { $name } ({ $size }) através do daemon Docker?
docker-delete-warning = Isto remove a etiqueta e elimina a imagem através do daemon Docker. A operação não pode ser anulada; as camadas ainda usadas por outras imagens são mantidas.
docker-delete-force = Forçar remoção
docker-delete-force-hover = Remover a imagem mesmo que contentores a estejam a usar (opção force do daemon).
docker-deleting = A eliminar a imagem...
docker-delete-done = Imagem { $name } eliminada: { $untagged } etiqueta(s) removida(s), { $deleted } camada(s) eliminada(s).
docker-delete-failed = Não foi possível eliminar a imagem: { $error }
docker-delete-container = Eliminar contentor
docker-delete-volume = Eliminar volume
docker-delete-container-confirm = Eliminar o contentor { $name } (camada de escrita { $size }, registo { $extra }) através do daemon Docker?
docker-delete-volume-confirm = Eliminar o volume { $name } ({ $size }) através do daemon Docker?
docker-delete-container-warning = Isto remove o contentor permanentemente através do daemon Docker. A operação não pode ser anulada.
docker-delete-volume-warning = Isto remove o volume e os seus dados permanentemente através do daemon Docker. A operação não pode ser anulada.
docker-delete-container-force-hover = Remover o contentor mesmo que esteja em execução (opção force do daemon).
docker-delete-volume-force-hover = Remover o volume mesmo que contentores o estejam a usar (opção force do daemon).
docker-deleting-container = A eliminar o contentor...
docker-deleting-volume = A eliminar o volume...
docker-delete-container-done = Contentor { $name } eliminado.
docker-delete-volume-done = Volume { $name } eliminado.
docker-delete-container-failed = Não foi possível eliminar o contentor: { $error }
docker-delete-volume-failed = Não foi possível eliminar o volume: { $error }
docker-hdr-created = Criado
docker-hdr-refs = Refs
docker-delete-title-multi = Eliminar imagens Docker
docker-delete-container-multi = Eliminar contentores
docker-delete-volume-multi = Eliminar volumes
docker-delete-confirm-multi = Eliminar { $count } imagens ({ $size } no total) através do daemon Docker?
docker-delete-container-confirm-multi = Eliminar { $count } contentores (camada de escrita { $size }, registo { $extra } no total) através do daemon Docker?
docker-delete-volume-confirm-multi = Eliminar { $count } volumes ({ $size } no total) através do daemon Docker?
docker-delete-more = ... e mais { $count }
docker-delete-done-multi = { $count } imagens eliminadas: { $untagged } etiqueta(s) removida(s), { $deleted } camada(s) eliminada(s).
docker-delete-container-done-multi = { $count } contentores eliminados.
docker-delete-volume-done-multi = { $count } volumes eliminados.
docker-delete-partial-multi = { $succeeded } de { $count } eliminados, { $failed } falharam. Primeiro erro: { $error }
badge-docker = Diretório de dados do Docker
badge-docker-vm = Disco virtual do Docker
badge-docker-area = Armazenamento Docker { $area }

# Cleanup
vis-mode-cleanup = 🧹 Limpeza
cleanup-desc = Diretórios conhecidos desta análise cujo espaço pode ser recuperado: ficheiros de compilação e caches que pode mover para o lixo, e caches do sistema que é melhor limpar com as próprias ferramentas.
cleanup-summary = Localizações: { $count }, podem libertar { $size }
cleanup-regenerable-total = { $size } recuperáveis diretamente
cleanup-tool-total = { $size } a limpar com ferramentas do sistema
cleanup-tier-regenerable = Regenerável
cleanup-tier-tool = Ferramenta do sistema
cleanup-empty = Nada conhecido para limpar nesta análise.
cleanup-analyzing = A procurar o que limpar na análise...
cleanup-run-command = Executar num terminal:
cleanup-copy = Copiar
cleanup-copied = Comando copiado para a área de transferência.
cleanup-age-days = Dias: { $days }
cleanup-age-fresh = Recente
cleanup-toast = 🗑 Encontrados { $size } de espaço recuperável — abra o separador Limpeza para rever.
cleanup-hdr-tier = Tipo
cleanup-hdr-title = O quê
cleanup-hdr-path = Localização
cleanup-hdr-age = Idade
cleanup-hdr-action = Ação

# Messages, plots, and what the cleanup tab finds
toast-snapshot-loaded = Captura instantânea carregada: { $name }
toast-snapshot-saved = Captura instantânea guardada: { $name }
toast-snapshot-load-failed = Não foi possível carregar a captura instantânea: { $error }
toast-snapshot-save-failed = Não foi possível guardar a captura instantânea: { $error }
toast-trashed = Movidos para o lixo: { $count }
toast-trash-failed = Não foi possível mover para o lixo: { $count }
toast-deleted = Eliminados permanentemente: { $count }
toast-delete-failed = Não foi possível eliminar: { $count }
toast-hardlinked = Substituídos por links físicos: { $count }
toast-softlinked = Substituídos por links simbólicos: { $count }
toast-link-failed = Não foi possível substituir por links: { $count }
toast-permission-denied = Permissão negada: { $count }. Tente executar com privilégios elevados.
file-dialog-all = Todos os ficheiros
file-dialog-compressed = Captura instantânea comprimida
file-dialog-plain = Captura instantânea não comprimida
modal-about-privacy = Política de Privacidade
extensions-none = (sem extensão)
plot-no-files = Não há dados de ficheiros para mostrar.
plot-folder-empty = A pasta selecionada não contém nada para mostrar.
plot-folder = Pasta: { $name }
plot-other = Outros
plot-axis-children = Conteúdo da pasta
plot-axis-cumulative = Tamanho acumulado
plot-waste-no-scan = Ainda não há dados de duplicados. Execute primeiro uma análise no localizador de duplicados.
plot-waste-none = Nenhum duplicado desperdiça espaço aqui.
plot-waste-total = Total de espaço desperdiçado:
plot-axis-extension = Extensão do ficheiro
plot-axis-wasted = Espaço desperdiçado
plot-box-too-few = Nenhuma extensão tem ficheiros suficientes para um diagrama de caixa.
plot-axis-top-extensions = Extensões mais frequentes
plot-axis-size = Tamanho do ficheiro
plot-axis-size-range = Intervalo de tamanho de ficheiro
plot-axis-count = Número de ficheiros
plot-axis-age = Dias desde a última alteração
plot-axis-space = Espaço em disco
plot-axis-modified = Ficheiros modificados
plot-time-empty = Não há datas de modificação para mostrar.
plot-time-hint = As duas cronologias ampliam e deslocam-se em conjunto.
plot-top-files = Os 5.000 maiores ficheiros
cleanup-what-cache = Cache do { $name }
cleanup-what-rust = Ficheiros de compilação do Rust
cleanup-what-node = Pacotes do Node.js
cleanup-what-venv = Ambiente virtual Python
cleanup-what-thumbnails = Miniaturas
cleanup-what-journal = Journal do systemd
cleanup-hint-command = Restaurado com `{ $command }`.
cleanup-hint-download = Transferido novamente quando necessário.
cleanup-hint-rebuild = Recriado quando necessário.
cleanup-hint-venv = Recriado a partir dos requisitos do projeto.
cleanup-hint-packages = Remove pacotes que já não estão instalados.
cleanup-hint-journal = Mantém os 100 MB mais recentes.

# --- The bars around the explorer and the treemap ---
filter-hint = Filtrar ficheiros e pastas
color-by = Cor por
color-by-type = Tipo
color-by-age = Idade
color-by-folder = Pasta
extensions-other = Tudo o resto
details-bytes = { $count } bytes
details-share = { $share } desta análise
status-selected = { $size } selecionados
age-month = Menos de um mês
age-half-year = 1–6 meses
age-year = 6–12 meses
age-two-years = 1–2 anos
age-older = Mais de 2 anos
age-unknown = Sem data
