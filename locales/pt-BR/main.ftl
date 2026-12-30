app-title = Gupi
menu-settings = Configurações
menu-show-main = Janela principal
menu-quit = Sair do Gupi
startup-welcome = Boas-vindas ao Gupi
temporary-setup-required = Conclua a configuração em Configurações para iniciar uma conversa temporária.
startup-checking = Verificando…
startup-quitting = Concluindo operações…
settings-pi-command = Executável do Pi
settings-path-help = Deixe em branco para localizar pi automaticamente ou informe o caminho absoluto do executável, sem argumentos.
settings-theme = Aparência
settings-language = Idioma
settings-save-pi = Salvar caminho do Pi
settings-reload = Recarregar
settings-write-current = Gravar no disco as configurações aplicadas (manter o rascunho)
theme-system = Sistema
theme-light = Claro
theme-dark = Escuro
language-system = Sistema
language-english = English
language-chinese = 简体中文
recovery-config-title = A configuração precisa de atenção
recovery-startup-title = Não foi possível iniciar o Gupi
error-instance-startup = Verifique as permissões da pasta de configuração ou feche outras instâncias do Gupi em execução e tente novamente.
recovery-pi-title = Configurar o Pi
recovery-confirm = Continuar? A recarga só descarta o rascunho se for concluída. O arquivo atual será copiado antes da redefinição.
recovery-backup = Backup
error-config-read = Não foi possível ler a configuração. Confira o local e as permissões e tente novamente.
error-config-parse = A configuração é inválida. Corrija o arquivo e recarregue ou faça um backup e redefina.
error-config-validation = Informe o nome de um executável ou um caminho absoluto para um executável, sem argumentos.
error-config-write = Não foi possível salvar. O rascunho e as configurações aplicadas foram mantidos. Confira o arquivo de configuração e tente novamente.
error-pi-probe = Não foi possível verificar o Pi. Confira o caminho do executável e o ambiente Node e tente novamente.
action-check-pi = Verificar o Pi novamente
action-reset = Fazer backup e redefinir
action-confirm = Confirmar
action-cancel = Cancelar
action-save = Salvar
home-ready = O Pi está disponível
home-description = Esta versão oferece configuração do ambiente e preferências da área de trabalho. O suporte a conversas será integrado na próxima etapa.
action-locate = Mostrar pasta de configuração
action-show-in-folder = Mostrar na pasta
error-pi-timeout = O Pi não concluiu a verificação da versão em 15 segundos.
error-pi-output = O Pi retornou mais conteúdo do que o permitido para uma verificação de versão.
error-pi-version = O Pi terminou com erro ou não retornou uma versão válida.
error-log = Não foi possível gravar o log. Confira a pasta de logs e as permissões.

setup-tagline = Seu espaço nativo na área de trabalho para o Pi
setup-intro = Uma configuração rápida para começar.
setup-start = Começar
setup-language-title = Do seu jeito
setup-search-language = Buscar idiomas…
setup-system-language = Idioma do sistema: { $language }
setup-appearance-title = Personalize a aparência
setup-color-mode = Modo de cor
setup-system-accent = Cor de destaque do sistema
setup-pi-title = Conectar ao Pi
setup-pi-step = Configuração do Pi
setup-pi-help = Verifique uma instalação local do Pi agora ou pule esta página e configure-a mais tarde.
setup-check-pi = Verificar Pi
setup-back = Voltar
setup-next = Continuar
setup-finish = Concluir configuração
setup-saving = Salvando…
light-themes = Temas claros
dark-themes = Temas escuros

# Espaço de conversas
conversation-new = Nova conversa
conversation-sidebar = Barra lateral de conversas
conversation-history = Histórico de conversas
conversation-restoring = Restaurando rascunhos…
conversation-discovering = Localizando conversas… { $count } arquivos
conversation-read-progress = { $completed } de { $total } arquivos lidos
conversation-refresh-progress = Atualizando { $completed } de { $total } arquivos
conversation-project = Escolher pasta de trabalho
conversation-project-search-placeholder = Buscar projetos
conversation-project-search-empty = Nenhum projeto correspondente
conversation-open-folder = Abrir pasta…
conversation-untitled = Conversa sem título
conversation-idle = Inativa
conversation-loading = Abrindo sessão
conversation-running = Em execução
conversation-failed = Erro que requer atenção
conversation-waiting = Aguardando resposta
conversation-search = Buscar conversas
conversation-refresh = Atualizar conversas
conversation-actions = Ações da sessão
conversation-sidebar-new = Nova conversa…
conversation-sidebar-projects = Projetos
conversation-sidebar-refresh = Atualizar o catálogo de conversas
conversation-sidebar-project-new = Nova conversa neste projeto
conversation-sidebar-project-actions = Ações do projeto { $project }
conversation-sidebar-session-actions = Ações da conversa { $session }
conversation-sidebar-show-project = Mostrar pasta do projeto
conversation-sidebar-copy-project-path = Copiar caminho da pasta do projeto
conversation-sidebar-show-session = Mostrar arquivo da sessão
conversation-sidebar-copy-session-path = Copiar caminho do arquivo da sessão
conversation-sidebar-expand-project = Expandir as conversas do projeto
conversation-sidebar-collapse-project = Recolher as conversas do projeto
conversation-sidebar-collapse-keep-current = Recolher as outras conversas e manter a atual
conversation-sidebar-project-unread =
    { $count ->
        [one] Uma conversa não lida
       *[other] { $count } conversas não lidas
    }
conversation-show-sidebar = Mostrar barra lateral de conversas
conversation-hide-sidebar = Ocultar barra lateral de conversas
conversation-scan-failed = Não foi possível carregar o catálogo de conversas
conversation-search-placeholder = Buscar nomes, mensagens ou caminhos de projetos
conversation-search-empty = Nenhuma conversa encontrada
conversation-rename = Renomear…
conversation-delete = Mover para a Lixeira
conversation-delete-failed = Não foi possível excluir a conversa. Veja os detalhes antes de tentar novamente.
conversation-copy-path = Copiar caminho
conversation-clone = Duplicar conversa
conversation-export = Exportar conversa como HTML…
conversation-exported = Conversa exportada para { $path }
conversation-stop = Interromper geração
conversation-stopping = Interrompendo…
conversation-stop-failed = Não foi possível interromper a geração.
conversation-close-run = Encerrar execução
conversation-show-less = Recolher lista
conversation-show-more = Mostrar mais { $count }
conversation-continue = Continuar daqui
conversation-fork = Criar uma ramificação a partir daqui
conversation-preview = Visualizando outra ramificação
conversation-return-current = Voltar à ramificação atual
conversation-welcome = Iniciar uma conversa
conversation-welcome-project = O que você quer fazer em { $project }?
conversation-empty-history = Ainda não há mensagens nesta conversa.
conversation-bottom = Ir para o fim
conversation-copy = Copiar
conversation-compaction = Resumo da compactação do contexto
conversation-branch-summary = Resumo da ramificação
conversation-working = Processando…
conversation-process = Ver processo
conversation-details = Mostrar ou ocultar detalhes
tool-detail-offset = Linha inicial:
tool-detail-line-limit = Limite de linhas solicitado:
tool-detail-timeout = Tempo limite (segundos):
tool-detail-output = Saída
tool-detail-input = Entrada
tool-detail-additional = Informações adicionais
tool-detail-error = Erro
tool-detail-glob = Padrão de arquivos:
tool-detail-ignore-case = Ignorar maiúsculas e minúsculas:
tool-detail-literal = Busca literal:
tool-detail-context = Linhas de contexto:
tool-detail-result-limit = Limite de resultados solicitado:
tool-detail-old-text = Texto original solicitado
tool-detail-new-text = Texto de substituição solicitado
tool-detail-truncated = O Pi truncou esta saída; o conteúdo exibido não é o resultado completo.
tool-detail-lines-truncated = O Pi encurtou algumas linhas dos resultados.
tool-detail-match-limit = Limite de correspondências atingido:
tool-detail-results-limited = Limite de resultados atingido:
tool-detail-entries-limited = Limite de entradas da pasta atingido:
tool-detail-full-output = Arquivo com a saída completa:
tool-detail-full-output-error = Não foi possível salvar a saída completa.
tool-detail-image-unavailable = Não foi possível exibir esta imagem.
conversation-role-user = Mensagem do usuário
conversation-role-assistant = Mensagem do assistente
conversation-role-tool = Resultado da ferramenta
conversation-event = Evento da sessão
conversation-close-history = Fechar histórico da conversa
conversation-source = Mostrar arquivo de origem da sessão
conversation-reconnect = Reconectar
conversation-interrupted = Execução interrompida; o conteúdo existente foi preservado.
conversation-no = Não
conversation-submit = Enviar
conversation-input = Escreva uma mensagem
composer-placeholder = Mensagem — / para comandos, @ para arquivos
conversation-model = Modelo
conversation-load-options = Conecte-se ao Pi para carregar modelos
conversation-thinking = Nível de raciocínio
conversation-unknown = Indisponível
conversation-context = Contexto da ramificação de execução atual
conversation-auto-compaction = Compactação automática
conversation-on = Ativada
conversation-off = Desativada
conversation-tokens = Total de entrada / saída
conversation-cache = Total lido / gravado no cache
conversation-cache-hit = Taxa recente de acertos do cache
conversation-cost = Custo informado pelo Pi
conversation-statistics = Estatísticas de uso
conversation-send = Enviar (Enter); Alt+Enter adiciona uma tarefa de acompanhamento
conversation-sending = Enviando…
conversation-graph-current = Atual
conversation-graph-preview = Visualização
conversation-graph-left = Mostrar ramificações à esquerda (ou role horizontalmente)
conversation-graph-right = Mostrar ramificações à direita (ou role horizontalmente)
conversation-graph-reveal = Mostrar seleção
conversation-graph-column = Grafo
conversation-graph-message = Mensagem
conversation-catalog-empty = Ainda não há conversas

conversation-thinking-content = Raciocínio
conversation-thinking-running = Pensando…
conversation-tool-group = Chamadas de ferramentas ({ $count })
conversation-tool-group-read = Leituras de arquivos ({ $count })
conversation-tool-group-bash = Comandos ({ $count })
conversation-tool-group-search = Buscas no projeto ({ $count })
conversation-tool-group-edit = Alterações em arquivos ({ $count })
conversation-tool-line = { $action } { $summary }
conversation-tool-action-read =
    { $state ->
        [running] Lendo
        [complete] Lido
        [failed] Falha ao ler
        *[unfinished] Leitura incompleta
    }
conversation-tool-action-write =
    { $state ->
        [running] Gravando
        [complete] Gravado
        [failed] Falha ao gravar
        *[unfinished] Gravação incompleta
    }
conversation-tool-action-edit =
    { $state ->
        [running] Editando
        [complete] Editado
        [failed] Falha ao editar
        *[unfinished] Edição incompleta
    }
conversation-tool-action-bash =
    { $state ->
        [running] Executando
        [complete] Executado
        [failed] Falha no comando
        *[unfinished] Comando incompleto
    }
conversation-tool-action-search =
    { $state ->
        [running] Buscando texto
        [complete] Busca de texto concluída
        [failed] Falha na busca de texto
        *[unfinished] Busca de texto incompleta
    }
conversation-tool-action-find =
    { $state ->
        [running] Buscando arquivos
        [complete] Busca de arquivos concluída
        [failed] Falha na busca de arquivos
        *[unfinished] Busca de arquivos incompleta
    }
conversation-tool-action-list =
    { $state ->
        [running] Listando diretório
        [complete] Diretório listado
        [failed] Falha ao listar diretório
        *[unfinished] Listagem de diretório incompleta
    }
conversation-tool-action-other =
    { $state ->
        [running] Chamando { $name }
        [complete] Chamada de { $name } concluída
        [failed] Falha ao chamar { $name }
        *[unfinished] Chamada incompleta
    }

conversation-processed = Processado por { $duration }
conversation-processed-failed = Falha após { $duration }
conversation-processed-stopped = Interrompido após { $duration }
conversation-copied = Copiado
conversation-copy-failed = Falha ao copiar. Tente novamente.
conversation-usage-title = Uso da solicitação
conversation-usage-model = Modelo
conversation-usage-request-model = Modelo solicitado
conversation-usage-response-model = Modelo de resposta
conversation-usage-response-indicator = Resposta { $model }
conversation-usage-provider = Provedor
conversation-usage-input = Tokens de entrada
conversation-usage-output = Tokens de saída
conversation-usage-cache-read = Tokens lidos do cache
conversation-usage-cache-write = Tokens gravados no cache
conversation-usage-total = Total de tokens
conversation-usage-cost = Custo

composer-context-used = Tokens usados
composer-context-limit = Capacidade do contexto
composer-context-percent = Contexto usado
composer-token-input = Total de tokens de entrada
composer-token-output = Total de tokens de saída
composer-token-cache-read = Total de tokens lidos do cache
composer-token-cache-write = Total de tokens gravados no cache
composer-token-usage = Uso de tokens da sessão

conversation-model-search = Buscar modelos…
conversation-model-empty = Nenhum modelo encontrado
conversation-thinking-off = Desativado
conversation-thinking-minimal = Mínimo
conversation-thinking-low = Baixo
conversation-thinking-medium = Médio
conversation-thinking-high = Alto
conversation-thinking-xhigh = Extra alto
conversation-thinking-max = Máximo

conversation-model-reasoning = Raciocínio
conversation-model-vision = Visão

conversation-history-reply = Resposta do assistente
conversation-history-brief = Resumido: mensagens do usuário e respostas finais
conversation-history-detailed = Detalhado: mensagens, ferramentas e resumos
conversation-history-progress = Progresso do assistente
conversation-history-thinking = Raciocínio
conversation-history-calls = Chamadas de ferramentas
conversation-history-failed = A execução falhou
conversation-history-stopped = Interrompida
conversation-history-empty = Resposta sem texto
composer-model-thinking = Modelo e nível de raciocínio
composer-model-refresh = Recarregar modelos e níveis de raciocínio
composer-thinking-unavailable = Não compatível
composer-model-loading = Carregando modelos…
composer-thinking-loading = Carregando níveis de raciocínio…
composer-model-confirming = Confirmando configurações do modelo…
composer-stats-loading = Carregando uso…
composer-stats-retry = Tentar carregar o uso novamente
conversation-checking-file = Verificando arquivo da conversa…
conversation-connecting = Conectando ao Pi…
conversation-history-loading = Carregando histórico da conversa…
conversation-history-refreshing = Atualizando histórico da conversa…
conversation-fork-options-loading = Carregando opções de ramificação…
conversation-fork-options-retry = Tentar carregar opções de ramificação novamente
history-canvas-zoom-in = Ampliar
history-canvas-zoom-out = Reduzir
history-canvas-fit = Ajustar árvore (0)
history-canvas-current = Localizar nó de execução
history-canvas-expand = Expandir { $count } nós
history-canvas-collapse = Recolher { $count } nós de processo, mantendo os marcadores de navegação
history-canvas-empty = Não há nós no histórico para exibir
history-canvas-help = Árvore da conversa: role ou arraste para mover, use pinça ou mais/menos para ajustar o zoom, as setas para selecionar, Enter para visualizar e E para expandir o próximo segmento

history-view-tree = Árvore
history-view-list = Lista
history-level-brief = Resumido
history-level-detailed = Detalhado
history-level-all = Tudo
history-level-all-description = Tudo: inclui configurações, rótulos e registros personalizados
history-scope-all = Todas as ramificações
history-scope-branch = Somente esta ramificação
history-model-change = Alteração do modelo
history-thinking-change = Alteração do nível de raciocínio
history-session-info = Alteração das informações da sessão
history-label-change = Alteração do rótulo
history-custom-record = Registro personalizado


history-content = Conteúdo
history-range = Escopo

command-palette = Paleta de comandos
command-focus-input = Focar entrada da conversa
command-model = Selecionar modelo e nível de raciocínio…
command-copy-last-answer = Copiar última resposta
command-compact = Compactar contexto
conversation-compacting = Compactando contexto…
command-history-description = Ver o histórico ou escolher uma mensagem do usuário para criar uma ramificação
command-show-history = Mostrar histórico
command-hide-history = Ocultar histórico
command-current-session = Sessão atual:
command-unavailable = Indisponível no estado atual
command-target-changed = Esta conversa não está mais disponível. Selecione outra.
command-scanning = Carregando conversas…
command-loading = Carregando comandos do Pi…
command-no-matches = Nenhum comando do Pi encontrado
conversation-reconnect-unconfirmed = Não foi possível confirmar a saída do processo do Pi. Reinicie o Gupi antes de reconectar.
action-retry = Tentar novamente

command-search-placeholder = Buscar ações ou digitar um comando
command-empty = Nenhum comando do Pi disponível nesta sessão

command-group-app = Aplicativo
command-group-extensions = Comandos de extensões
command-group-skills = Habilidades
command-group-prompts = Modelos de prompt
command-scope-user = Pessoal
command-scope-project = Projeto
command-scope-temporary = Temporário
command-connection-unavailable = O Pi não está pronto
command-dismiss = Fechar
command-complete = Concluir
command-send-text = Enviar
command-execute = Executar

command-scope-current = Sessão atual

conversation-working-duration = Processando há { $duration }
conversation-tool-group-skill = Leituras de habilidades ({ $count })
conversation-shell-line = { $shell } · { $action } { $summary }
conversation-tool-action-skill =
    { $state ->
        [running] Lendo habilidade
        [complete] Habilidade lida
        [failed] Falha ao ler habilidade
       *[unfinished] Leitura de habilidade incompleta
    }

# Configurações unificadas
settings-page-general = Geral
settings-page-pi = Pi
settings-page-keys = Atalhos de teclado
settings-page-skills = Habilidades
settings-page-prompts = Prompts
settings-page-about = Sobre
settings-key-reset = Restaurar padrão
settings-key-reset-all = Restaurar todos os padrões
settings-key-reset-all-confirm = Restaurar os atalhos padrão? Todos os atalhos personalizados serão removidos.
settings-key-clear = Limpar atalho
settings-key-cancel = Cancelar alterações
settings-key-unbound = Nenhum atalho atribuído
settings-key-recording = Pressione um atalho ou Esc para cancelar
settings-key-conflict = Atalho inválido ou em conflito
settings-key-invalid = Informe um atalho válido ou deixe vazio para desatribuir
settings-resource-refresh = Recarregar
settings-resource-reload-help = Somente recursos pessoais. Recarregue as sessões existentes manualmente para aplicar as alterações.
settings-resource-working = Em andamento…
settings-resource-pi-required = Salve e verifique um executável do Pi válido nas configurações do Pi primeiro.
settings-resource-invalid-name = Use um nome de arquivo válido sem separadores de caminho.
settings-resource-register = Adicionar local
settings-resource-create = Criar
settings-resource-empty = Nenhum recurso encontrado.
settings-resource-delete = Mover para a Lixeira
settings-resource-save = Salvar texto
shortcut-save-task = Salvar
settings-resource-loading = Lendo texto…
settings-resource-confirm-remove = Somente o arquivo selecionado vai para a lixeira; a pasta é mantida.
settings-package-install = Instalar pacote
settings-package-update = Atualizar
settings-package-remove = Remover
settings-package-source-help = Origem do pacote: npm:nome, uma URL Git ou um caminho local absoluto.
settings-package-extensions = Extensões { $count }
settings-package-skills = Habilidades { $count }
settings-package-prompts = Prompts { $count }
settings-package-themes = Temas { $count }
settings-skill-search = Buscar habilidades por nome, descrição, caminho ou origem
settings-skill-collapse = Recolher
settings-resource-edit = Editar…
settings-about-gupi = Versão
settings-about-pi = Versão
settings-about-path = Caminho resolvido
settings-about-status = Status da verificação
settings-about-unavailable = Ainda indisponível
settings-editor-discard = Descartar alterações de texto não salvas?
settings-package-confirm-remove = Remove o pacote do escopo Pi selecionado. As pastas de origem locais são mantidas.
settings-extension-heading = Extensões independentes
settings-template-heading = Modelos de comando
settings-system-heading = Prompts do sistema
settings-config-heading = Arquivo de configuração
settings-config-open = Abrir arquivo de configuração
settings-mode-help = Siga o sistema para alternar automaticamente entre os temas claro e escuro.
settings-light-help = Usado quando o modo claro está ativo.
settings-dark-help = Usado quando o modo escuro está ativo.
settings-pi-unsaved = Caminho não salvo. A verificação valida a entrada atual sem salvá-la.
settings-pi-saved = O caminho atual está salvo. Verifique novamente para confirmar que o Pi está disponível.
settings-resource-location = Mostrar local
settings-package-source = Origem do pacote
settings-package-empty = Nenhum pacote pessoal do Pi instalado.
settings-package-resources-empty = Nenhum recurso declarado foi encontrado neste pacote.
settings-resource-name = Nome
settings-resource-none = Ainda não há recursos pessoais deste tipo.
settings-resource-view = Visualizar
settings-resource-readonly-badge = Somente leitura
settings-source-personal = Pessoal
settings-source-external = Externo
settings-system-replace = Substituir o prompt padrão do sistema
settings-system-replace-help = Substitui completamente o prompt padrão do sistema do Pi.
settings-system-append = Acrescentar instruções pessoais
settings-system-append-help = Mantém o prompt padrão do sistema e acrescenta estas instruções.
settings-resource-success = A operação em “{ $target }” foi concluída. Recarregue as sessões existentes manualmente.
settings-resource-failed = A operação em “{ $target }” falhou.
settings-about-help = Mostra o resultado mais recente da verificação do caminho salvo. Abra as configurações do Pi para verificar novamente.
settings-key-reveal-session = Mostrar arquivo da sessão

settings-key-group-app = Aplicativo
settings-key-group-conversation = Conversa
settings-key-group-files = Arquivos da sessão

settings-package-kind-extensions = Extensões
settings-package-kind-skills = Habilidades
settings-package-kind-themes = Temas
settings-package-kind-prompts = Prompts

settings-template-search = Buscar modelos por nome, descrição ou origem
settings-template-collapse = Recolher visualização

temporary-title = Conversas temporárias
attachment-add = Anexar arquivos
attachment-remove = Remover anexo
attachment-file = Arquivo
attachment-clipboard = Imagem da área de transferência
image-preview-close = Fechar visualização
image-preview-open = Abrir visualização da imagem
image-preview-zoom-in = Ampliar
image-preview-zoom-out = Reduzir
shortcut-global = Atalhos globais
shortcut-launcher = Janela temporária
shortcut-add = Adicionar tarefa de modelo…
shortcut-edit = Editar tarefa de modelo…
shortcut-delete = Excluir tarefa de modelo
shortcut-name = Nome
shortcut-template = Modelo de comando
shortcut-source = Origem da entrada
shortcut-selection = Texto selecionado
shortcut-clipboard = Área de transferência
shortcut-fallback = Texto selecionado; caso contrário, área de transferência
shortcut-model = Modelo
shortcut-thinking = Nível de raciocínio
shortcut-default-model = Modelo padrão do Pi
shortcut-default-thinking = Nível de raciocínio padrão do Pi
shortcut-personal = Pessoal
shortcut-template-required = Selecione um modelo de comando.
shortcut-reload-options = Recarregar opções
temporary-prewarm = Pré-aquecer conversas temporárias
temporary-prewarm-help = Manter um processo Pi pronto em segundo plano para iniciar conversas temporárias mais rápido. Nas medições, usa cerca de 60 MB de memória, dependendo das extensões, e antecipa a inicialização delas, a atualização do estado de login e as solicitações de rede.
temporary-clean-released = Espaços de trabalho liberados
temporary-clean = Limpar
temporary-clean-help = Move para a Lixeira os espaços de trabalho temporários liberados. Conversas ativas são mantidas.
temporary-cleaned = Espaços de trabalho movidos para a Lixeira
shortcut-tasks = Tarefas de modelo

shortcut-select-template = Escolher um modelo de prompt

temporary-search-placeholder = Buscar conversas temporárias
temporary-search-empty = Nenhuma conversa temporária encontrada
temporary-toggle-input = Alternar entrada
temporary-hide = Ocultar
session-search-open = Abrir conversa

temporary-actions = Ações
temporary-paste-answer = Colar última resposta
temporary-reveal-workspace = Mostrar pasta de trabalho
temporary-search-actions = Buscar ações…
temporary-switch-session = Alternar conversa temporária
temporary-paste-failed = A resposta foi copiada. A colagem automática falhou. Confira a permissão de Acessibilidade e o aplicativo de destino ou cole manualmente.
temporary-session-1 = Alternar para conversa temporária 1
temporary-session-2 = Alternar para conversa temporária 2
temporary-session-3 = Alternar para conversa temporária 3
temporary-session-4 = Alternar para conversa temporária 4
temporary-session-5 = Alternar para conversa temporária 5
temporary-session-6 = Alternar para conversa temporária 6
temporary-session-7 = Alternar para conversa temporária 7
temporary-session-8 = Alternar para conversa temporária 8
temporary-session-9 = Alternar para a última conversa temporária
temporary-send = Enviar
temporary-trash = Mover conversa temporária para a Lixeira
settings-key-stop-or-hide = Interromper geração / ocultar janela temporária

conversation-queue-title = Na fila ({ $count })
conversation-queue-steer = Direcionar turno atual
conversation-queue-follow-up = Tarefa de acompanhamento
conversation-queue-restore = Devolver todo o texto da fila ao rascunho
conversation-queue-clear = Limpar todas as mensagens da fila
conversation-queue-no-text = Mensagem sem texto
conversation-queue-unavailable = O conteúdo da fila ainda não está disponível
conversation-queue-text-only = Ao devolver a fila, somente o texto é restaurado; imagens na fila não podem ser restauradas.

conversation-retry-countdown = Nova tentativa { $attempt }/{ $total } em cerca de { $seconds }s
conversation-retry-waiting = Nova tentativa { $attempt }/{ $total }: aguardando o Pi
conversation-summary-retry-countdown = Nova tentativa do resumo { $attempt }/{ $total } em cerca de { $seconds }s
conversation-summary-retry-waiting = Nova tentativa do resumo { $attempt }/{ $total }: aguardando o Pi

message-details-open = Ver detalhes…
message-details-copy-all = Copiar tudo
tool-detail-command = Comando
tool-detail-content = Conteúdo
tool-detail-changes = Alterações

settings-notifications = Notificações
settings-notification-help = As notificações do sistema mostram uma descrição genérica. Abra a notificação para voltar à conversa. A contagem de itens não lidos é limpa quando a conversa fica aberta em primeiro plano.
settings-notification-waiting = Notificar quando uma resposta for necessária em segundo plano
settings-notification-failures = Notificar quando uma tarefa falhar em segundo plano
settings-notification-plugins = Enviar lembretes de extensões como notificações do sistema em segundo plano
settings-notification-attention = Solicitar atenção quando uma resposta for necessária em segundo plano
settings-notification-completion = Notificações de resposta concluída
notification-off = Desativadas
notification-background = Somente em segundo plano
notification-always = Sempre
notification-waiting = Aguardando sua resposta
notification-completed = Sua resposta está pronta
notification-failed = Uma tarefa requer atenção após uma falha
notification-plugin = Lembretes de extensões
notification-unread = Conversas não lidas
notification-running = Em execução
notification-clear = Limpar lembretes
notification-session-notices = Avisos da conversa

settings-icon-theme = Ícone do aplicativo
settings-icon-theme-help = Altera o logotipo no aplicativo e o ícone do Dock do macOS enquanto o Gupi está em execução. O Finder e a barra de tarefas do Windows mantêm o ícone empacotado.
icon-theme-classic = Clássico
icon-theme-classic-gradient = Clássico com gradiente
icon-theme-color = Pi colorido
icon-theme-color-gradient = Pi com gradiente
icon-theme-pride = Arco-íris
icon-theme-ukraine = Ucrânia
icon-theme-ukraine-gradient = Ucrânia com gradiente

language-traditional-chinese = 繁體中文
language-japanese = 日本語
language-korean = 한국어
language-german = Deutsch
language-french = Français
language-spanish = Español
language-portuguese-brazil = Português (Brasil)
menu-about = Sobre o Gupi
menu-conversation = Conversa
menu-edit = Editar
menu-view = Exibir
menu-window = Janela
menu-help = Ajuda
menu-services = Serviços
menu-hide = Ocultar o Gupi
menu-hide-others = Ocultar outros
menu-show-all = Mostrar tudo
menu-undo = Desfazer
menu-redo = Refazer
menu-cut = Recortar
menu-copy = Copiar
menu-paste = Colar
menu-select-all = Selecionar tudo
menu-minimize = Minimizar
menu-zoom = Zoom
menu-fullscreen = Alternar tela cheia
menu-docs = Guia do usuário do Gupi
menu-pi-docs = Documentação do Pi
menu-report-issue = Relatar um problema
menu-logs = Mostrar logs
menu-copy-diagnostics = Copiar diagnóstico
settings-permissions = Permissões do sistema
settings-accessibility-help = Selecionar texto e colar em outro aplicativo pode exigir acesso à Acessibilidade. Ative o Gupi nos Ajustes do Sistema e tente novamente. Se a colagem falhar, ainda será possível copiar a resposta.
settings-accessibility-open = Ajustes de Acessibilidade
settings-notification-permission-help = Se os alertas ou o emblema do Dock não aparecerem, permita notificações e emblemas para o Gupi nos Ajustes do Sistema. A permissão é solicitada no primeiro uso do recurso.
settings-notification-permission-open = Ajustes de notificações
settings-native-language-help = O idioma do aplicativo muda imediatamente. Reinicie o Gupi para aplicar o idioma às caixas de diálogo do macOS. As caixas de diálogo do Windows seguem o idioma de exibição do Windows.
settings-diagnostics-help = Inclui a versão do aplicativo, a plataforma, o comando do Pi e os locais dos arquivos de configuração e log. Não inclui conversas, credenciais nem variáveis de ambiente.

setup-preferences-title = Idioma e aparência
setup-preferences-step = Idioma e aparência
setup-appearance-options = Escolher tema e ícone
setup-pi-install-guide = Instalar o Pi
setup-pi-model-guide = Conectar a um modelo
setup-desktop-title = Atalhos e notificações
setup-desktop-step = Atalhos e notificações
setup-desktop-help = Você pode alterar essas opções mais tarde em Configurações.
setup-page-skip = Pular esta página
setup-skip-all = Usar padrões
setup-pi-later = Configurar o Pi mais tarde
action-open = Abrir

conversation-plugin-message = Mensagem do plugin
conversation-session-info-command = Informações da conversa…
conversation-session-info-title = Informações da conversa
conversation-session-info-identity = Identidade e localização
conversation-session-info-name = Conversa
conversation-session-info-id = ID da sessão do Pi
conversation-session-info-directory = Diretório de trabalho
conversation-session-info-file = Arquivo da sessão
conversation-session-info-not-saved = Ainda não salva
conversation-session-info-runtime = Configuração de execução
conversation-session-info-model = Modelo
conversation-session-info-thinking = Nível de raciocínio
conversation-session-info-usage = Uso
conversation-session-info-input = Tokens de entrada
conversation-session-info-output = Tokens de saída
conversation-session-info-cache-read = Leituras do cache
conversation-session-info-cache-write = Gravações no cache
conversation-session-info-cost = Custo informado pelo Pi
conversation-session-info-context = Contexto atual (tokens / janela / uso)
conversation-session-info-context-value = { $tokens } de { $window } tokens ({ $percent })
conversation-session-info-counts = Estatísticas da conversa
conversation-session-info-user-messages = Mensagens do usuário
conversation-session-info-assistant-messages = Mensagens do assistente
conversation-session-info-tool-calls = Chamadas de ferramenta
conversation-session-info-tool-results = Resultados de ferramentas
conversation-session-info-total-messages = Total de mensagens

conversation-find = Buscar na conversa
conversation-find-placeholder = Buscar na conversa
conversation-find-count = { $current } de { $total }
conversation-find-previous = Resultado anterior (Shift+Enter)
conversation-find-next = Próximo resultado (Enter)
composer-find = Buscar no rascunho
composer-match-case = Diferenciar maiúsculas e minúsculas
composer-replace = Substituir
composer-replace-all = Substituir tudo
conversation-find-close = Fechar busca (Esc)

# Composer resources
command-select-resource = Inserir na mensagem
command-group-files = Arquivos e pastas
resource-files-loading = Buscando arquivos e pastas do projeto…
resource-open-file = Abrir arquivo
resource-skill-content = Instruções do Skill
resource-template-unreadable = Não foi possível ler o modelo de prompt. Recarregue os recursos e tente novamente.
resource-template-unused-files = Este modelo não inclui todos os argumentos dos arquivos referenciados. Adicione os parâmetros ausentes (por exemplo, $ARGUMENTS) ou remova essas referências antes de enviar.
resource-search-files = Buscar arquivos e pastas do projeto…
resource-choose-files = Escolher arquivos ou pastas…

resource-edit-in-composer = Escolha um recurso aqui e edite os argumentos no campo da mensagem.
resource-template-unclosed-quote = Feche as aspas nos argumentos do modelo antes de enviar referências a arquivos.

resource-answer-required = Escolha uma resposta antes de enviar.

menu-check-updates = Buscar atualizações…
updates-title = Atualizações
updates-check = Buscar atualizações
updates-automatic = Buscar atualizações automaticamente
updates-automatic-help = Busca novas versões no GitHub a cada hora. Você escolhe quando baixar.
updates-idle = Verifique se há uma nova versão do Gupi.
updates-checking = Buscando atualizações
updates-current = Você está na versão mais recente
updates-unpublished = Nenhuma versão estável foi publicada ainda.
updates-available = Gupi { $version } está disponível
updates-release = Notas da versão e downloads
updates-install-help = Atualize com o instalador ou gerenciador de pacotes usado para instalar o Gupi.
updates-error-network = Não foi possível buscar atualizações. Verifique a conexão e tente novamente.
updates-error-rate-limit = O limite de solicitações do GitHub foi atingido. Tente novamente mais tarde.
updates-error-response = Não foi possível ler as informações da versão. Tente novamente mais tarde.

updates-install = Baixar e instalar…
updates-native-progress = Conclua a atualização na janela de atualização.
updates-install-failed = Não foi possível concluir a atualização. Tente novamente ou reabra o Gupi e verifique os logs.
updates-installing = Atualizando para o Gupi { $version }
updates-install-failed-title = Não foi possível instalar o Gupi { $version }
updates-install-failed-help = Você pode continuar usando esta versão. Tente novamente ou verifique a causa nos logs.
updates-restart-help = A instalação salva os rascunhos, fecha as conexões com o Pi e reinicia o Gupi.
updates-show-progress = Ver o progresso da atualização…

shortcut-screenshot = Captura de tela
screenshot-failed = Não foi possível capturar a tela. Tente novamente.
screenshot-permission-required = É necessária permissão para gravar a tela. Permita o Gupi em Ajustes do Sistema → Privacidade e Segurança → Gravação da Tela e tente novamente. Se o macOS solicitar que reinicie o Gupi, faça isso primeiro.

# Project files and source preview
files-title = Arquivos
files-panel = Área de trabalho
files-close = Fechar painel
files-refresh = Atualizar pasta
files-preview = Prévia
files-readonly = Somente leitura
files-wrap = Quebrar linhas
files-reload = Recarregar arquivo
files-loading = Lendo…
files-expanded = Expandido
files-collapsed = Recolhido
files-incomplete = Não foi possível ler algumas entradas. Tentar novamente
files-read-failed = Não foi possível ler o arquivo ou a pasta. Tentar novamente
files-unsupported = Não é possível visualizar este arquivo
files-too-large = Limite de prévia excedido (1 MiB ou 20.000 linhas)
files-long-line = Linhas longas: realce de sintaxe desativado
files-no-session = Selecione uma conversa para explorar os arquivos do projeto

files-actions = Ações do arquivo
files-directory-actions = Ações da pasta
files-show-tree = Mostrar árvore de arquivos
files-hide-tree = Ocultar árvore de arquivos
files-copy-path = Copiar caminho
files-reveal = Mostrar na árvore de arquivos
files-close-source = Fechar arquivo
files-focus-source = Focar código
files-conversation = Conversa
files-conversation-busy = Conversa, respondendo
files-view = Visualização
files-source = Código

files-link-label = { $name } — link simbólico
files-link-directory-label = { $name } — pasta vinculada, { $state }
files-link-unavailable-label = { $name } — destino do link indisponível
files-link-unavailable = Destino do link indisponível

# Settings and shortcuts redesign
settings-page-packages = Pacotes
settings-app-language = Idioma do app
settings-config-location = Local
settings-temporary-storage = Armazenamento de conversas temporárias
settings-accessibility = Acessibilidade
settings-open-system-settings = Abrir configurações do sistema
settings-color-mode-label = Modo
settings-light-help-active = Usado no modo claro. Em uso agora.
settings-dark-help-active = Usado no modo escuro. Em uso agora.
settings-icon-theme-help-other = Altera o logotipo no app. A barra de tarefas e o gerenciador de arquivos mantêm o ícone do pacote.
settings-notification-background-heading = Atividade em segundo plano
settings-notification-completion-heading = Resposta concluída
settings-notification-permission-help-windows = Se os alertas não aparecerem, permita as notificações do Gupi nas Configurações do Windows. A permissão é solicitada no primeiro uso.
settings-pi-status-ready = Disponível · { $version } · { $path }
settings-pi-draft = Não salvo
settings-pi-saved-tag = Salvo
settings-diagnostics = Diagnóstico
settings-open-pi = Abrir configurações do Pi
settings-resource-actions = Mais ações
settings-resource-delete-ellipsis = Mover para a Lixeira…
settings-resource-from-package = De { $package }
settings-resource-open-package = Mostrar pacote
settings-key-customized = Personalizado
settings-key-customized-only = Somente personalizados
settings-key-group-system = Atalhos globais
settings-key-system-help = Esses atalhos funcionam enquanto o Gupi estiver aberto, mesmo com outro app ativo.
settings-key-group-workspace = Espaço de trabalho e arquivos
settings-key-reset-all-ellipsis = Restaurar todos os padrões…
settings-key-confirm = Confirmar
settings-key-unsaved = Não salvo
settings-key-scope-any-window = Qualquer janela do Gupi
settings-key-scope-palette = Janelas principal, temporária e de início
settings-key-scope-conversation = Conversas nas janelas principal e temporária
settings-key-scope-messages = Quando a lista de mensagens está em foco
settings-key-scope-stop = Janela principal: parar · Janela temporária: ocultar
settings-key-scope-temporary = Janela temporária
settings-key-scope-temporary-paste = Janela temporária; Enter sozinho não age em campos de texto
settings-key-search = Pesquisar atalhos
settings-key-search-keystroke = Pesquisar por teclas
settings-key-search-clear = Limpar pesquisa por teclas
settings-key-sessions = Alternar para conversa temporária 1–9
settings-key-sessions-expand = Mostrar tudo
settings-key-sessions-collapse = Recolher
settings-key-show-conflict = Mostrar
settings-key-used-by = Já usado por “{ $command }” ({ $scope })
settings-key-task-actions = Ações da tarefa
settings-key-task-description = /{ $template } · { $source }
settings-key-task-enabled = Ativar tarefa
shortcut-delete-ellipsis = Excluir tarefa de modelo…

# Package catalog
packages-installed-tab = Instalados
packages-browse-tab = Explorar
packages-search = Pesquisar pacotes
packages-source-npm = Os resultados vêm de pacotes npm com a palavra-chave “pi-package”.
packages-directory = Diretório de pacotes do Pi
packages-loading = Carregando…
packages-retry = Tentar novamente
packages-installed = Instalado
packages-previous = Anterior
packages-next = Próximo
packages-back = Voltar
packages-latest = Última versão publicada { $version }
packages-publisher = Publicado por { $publisher }
packages-repository = Repositório
packages-npm = Página do npm
packages-install-source = Origem da instalação
packages-declared = Conteúdo declarado
packages-undeclared = O pacote não declara o conteúdo; ele será listado após a instalação.
packages-installed-version = { $version } instalada
packages-files-missing = Arquivos ausentes
packages-trust = Pacotes executam código com suas permissões.
packages-done = Concluído. Recarregue as sessões existentes ou inicie uma nova para aplicar a mudança.
packages-failed = O Pi informou um erro:
packages-install = Instalar
packages-copy-source = Copiar origem da instalação
packages-open-repository = Abrir repositório
packages-open-npm = Abrir página do npm
packages-problem-network = Não foi possível acessar o registro do npm. Verifique a conexão e tente novamente.
packages-problem-rate-limited = O registro do npm está limitando as solicitações. Tente mais tarde.
packages-problem-not-found = Pacote não encontrado.
packages-problem-invalid = O registro do npm retornou uma resposta inesperada.
settings-package-install-source = Instalar de uma origem…
settings-package-remove-ellipsis = Remover…

# Package browser layout
packages-source-short = npm · pi-package
packages-page = Página { $page }
packages-page-empty = Nenhum pacote correspondente nesta página.
packages-close = Fechar detalhes
packages-local-unavailable = As informações dos pacotes locais estão indisponíveis. Atualize os recursos para habilitar as ações dos pacotes.
packages-refresh-details = Recarregar

## Pi settings
settings-domain-label = Área de configurações
settings-domain-gupi = Gupi
settings-domain-pi = Pi
settings-page-connection = Conexão
settings-page-pi-conversation = Conversa
settings-page-pi-network = Rede
pi-group-model = Modelo padrão
pi-group-context = Contexto
pi-group-queue = Fila de mensagens
pi-group-images = Imagens
pi-group-proxy = Proxy
pi-group-retry = Novas tentativas
pi-field-model = Modelo padrão
pi-field-model-help = Padrão para novas conversas; o escopo pode selecionar outro modelo inicial.
pi-field-model-auto = Automático
pi-field-model-unavailable = Este modelo não está disponível no momento.
pi-field-thinking = Nível de raciocínio padrão
pi-thinking-unsupported = { $level } (não compatível com este modelo)
pi-field-compaction = Compactação automática
pi-field-reserve = Tokens reservados para a resposta
pi-field-reserve-help = Tokens deixados livres para a resposta do modelo ao compactar.
pi-field-keep = Tokens recentes mantidos
pi-field-keep-help = Contexto recente que a compactação não resume.
pi-field-steering = Mensagens de direcionamento
pi-field-follow-up = Mensagens de acompanhamento
pi-delivery-one = Uma de cada vez
pi-delivery-all = Todas de uma vez
pi-field-auto-resize = Reduzir imagens grandes
pi-field-auto-resize-help = Reduz as imagens para no máximo 2000×2000 antes do envio.
pi-field-block-images = Não enviar imagens ao modelo
pi-field-proxy = Proxy HTTP
pi-field-proxy-help = Aplica-se às solicitações do Pi, não às do Gupi.
pi-edit-in-global = Editar em Global
pi-value-unset = Não definido
pi-field-retry = Nova tentativa automática
pi-field-max-retries = Máximo de tentativas
pi-field-base-delay = Espera inicial (ms)
pi-field-max-delay = Espera máxima (ms)
pi-source-default = Padrão
pi-source-global = Global
pi-source-project = Projeto
pi-unsaved = Não salvo
pi-changed-on-disk = Alterado no arquivo depois da leitura.
pi-invalid-count = Digite um número inteiro maior ou igual a 0.
pi-menu-inherit = Usar valor global
pi-menu-default = Restaurar padrão
pi-field-actions = Ações do campo
pi-scope-global = Global
pi-scope-label = Escopo das configurações
pi-trust-untrusted = Não confiável
pi-trust-untrusted-help = O Pi não usará as configurações deste projeto até que você confie nele.
pi-trust-action = Confiar no projeto…
pi-trust-title = Confiar em “{ $name }”?
pi-trust-body = O Pi carregará as configurações e os recursos de projeto desta pasta, instalará os pacotes do projeto e executará as extensões do projeto. As pastas superiores não serão consideradas confiáveis.
pi-trust-confirm = Confiar no projeto
pi-settings-save = Salvar
pi-settings-discard = Descartar
pi-settings-file-actions = Mais ações
pi-settings-open-file = Abrir settings.json
pi-settings-reload = Recarregar
pi-settings-invalid = Corrija os campos destacados antes de salvar.
pi-settings-conflict = Algumas configurações mudaram no arquivo depois da leitura. Recarregue e salve novamente.
pi-settings-locked = Outro processo está usando o arquivo de configurações. Tente novamente.
pi-settings-unsaved-title = Salvar configurações do Pi?
pi-settings-unsaved-body = Suas alterações nas configurações do Pi não foram salvas.
pi-settings-loading = Carregando…
pi-settings-unsupported = Editar as configurações do Pi aqui requer o Pi 1.1.0 ou posterior. Instalado: { $version }.
pi-settings-unavailable = O Pi não está disponível. Verifique a página Conexão.
pi-models-loading = Carregando modelos…
pi-models-retry = Tentar novamente
pi-project-settings = Configurações do Pi do projeto…

pi-scope-choose-folder = Escolher pasta do projeto…
pi-scope-choose-folder-action = Escolher
settings-resource-group-project = Este projeto
settings-resource-group-inherited = Herdado do global
settings-source-project = Este projeto
settings-resource-same-global = Mesmo nome do global · projeto primeiro
settings-resource-same-project = Mesmo nome do projeto · projeto primeiro
settings-resource-not-loaded = Não carregado (projeto não confiável)
settings-resource-edit-global = Editar no global
settings-resource-none-project = A pasta .pi deste projeto ainda não tem nenhum.
settings-system-project-file = Arquivo do projeto
settings-system-uses-global = Usa o global
settings-system-use-global = Usar o global
settings-system-use-global-title = Voltar a usar { $file } global?
settings-system-use-global-body = O arquivo do projeto vai para a lixeira e o Pi volta a usar o arquivo global.
settings-editor-changed = O arquivo mudou depois de aberto, então não foi salvo. Leia de novo para descartar estas edições, ou cancele.
settings-editor-reload = Recarregar
settings-editor-unsaved-title = Salvar as alterações em { $file }?
settings-editor-unsaved-body = As alterações de texto ainda não foram salvas.

pi-project-settings-folder = Configurações do Pi do projeto — { $folder }

packages-install-project = Instalar no projeto { $folder }
packages-project-delta = Filtros do pacote global · somente leitura
packages-project-filtered = Filtrado neste projeto
packages-project-replaced = Substituído pelo projeto
packages-project-replaces = Substitui o pacote global

settings-resource-disabled = Desativado
settings-theme-heading = Temas independentes
settings-project-package-empty = Nenhum pacote neste projeto.

pi-model-scope = Escopo de modelos
pi-model-scope-help = Novas conversas usam o modelo padrão se ele estiver neste escopo; caso contrário, usam o primeiro modelo correspondente. Isso não restringe os modelos selecionáveis durante a conversa.
pi-model-scope-add-model = Adicionar modelo…
pi-model-scope-add-pattern = Adicionar padrão
pi-model-scope-up = Mover para cima
pi-model-scope-down = Mover para baixo
pi-model-scope-delete = Remover padrão
pi-model-scope-unrestricted = Sem restrições
pi-model-scope-unrestricted-project = Sem restrições (substitui o global)
pi-model-scope-blank = Os padrões não podem estar vazios.
pi-model-scope-malformed = O valor deve ser uma lista de strings. Corrija-o no arquivo de configurações.

conversation-edited-files = { $count ->
    [one] { $count } arquivo editado
   *[other] { $count } arquivos editados
    }
conversation-edit-write = Gravação
conversation-edit-error = Erro
conversation-written-content = Conteúdo gravado
conversation-edit-operation = Operação { $index }
conversation-edit-more-files = { $count ->
    [one] Mostrar mais { $count } arquivo
   *[other] Mostrar mais { $count } arquivos
    }
conversation-edit-less-files = Mostrar menos arquivos
conversation-edit-more-operations = { $count ->
    [one] Mostrar mais { $count } operação
   *[other] Mostrar mais { $count } operações
    }
conversation-edit-previous-operations = Operações anteriores
conversation-edit-stats-tooltip = Linhas líquidas adicionadas e removidas dos patches registrados combinados. Gravações e arquivos que não podem ser combinados são excluídos; não é uma comparação completa do espaço de trabalho.
conversation-edit-file-label = { $path } — { $state }
conversation-edit-operation-stats-tooltip = Linhas adicionadas e removidas neste patch registrado.
conversation-edit-uncombined = Não foi possível combinar; exibindo operações

# Advanced Pi settings
settings-page-pi-tools = Ferramentas e ambiente
pi-group-tools = Ferramentas
pi-group-shell = Shell
pi-group-package-command = Gerenciador de pacotes
pi-group-privacy-trust = Privacidade e confiança
pi-group-advanced = Avançado
pi-group-provider = Novas tentativas do provedor
pi-field-default-tools = Ferramentas padrão
pi-field-codemode-mode = Modo Codemode
pi-field-codemode-budget = Orçamento de declarações
pi-field-shell-path = Caminho do shell
pi-field-shell-prefix = Prefixo do comando
pi-field-npm-command = Comando npm
pi-field-telemetry = Telemetria de instalação
pi-field-project-trust = Confiança padrão do projeto
pi-field-model-thinking = Níveis de raciocínio por modelo
pi-field-model-overrides = Compactação por modelo
pi-field-budget-minimal = Mínimo
pi-field-budget-low = Baixo
pi-field-budget-medium = Médio
pi-field-budget-high = Alto
pi-field-cache-warming = Pré-aquecimento do cache
pi-field-transport = Transporte
pi-field-http-timeout = Tempo ocioso HTTP (ms)
pi-field-websocket-timeout = Tempo de conexão WebSocket (ms)
pi-field-provider-timeout = Tempo limite da solicitação (ms)
pi-field-provider-retries = Número de tentativas
pi-field-provider-delay = Espera máxima de nova tentativa (ms)
pi-timeout-disabled = Desativar
pi-tools-startup-help = Extensões e MCP podem ativar mais ferramentas. Não é uma restrição de segurança nem uma lista em tempo real.
pi-map-add-model = Adicionar modelo
pi-map-remove-local = Remover substituição local
pi-model-thinking-help = Na inicialização, o nível explícito e a sessão têm prioridade; ao trocar de modelo, este valor é usado. Um sufixo de raciocínio tem prioridade.
pi-model-overrides-help = Cada valor de tokens é herdado separadamente. Apenas os campos alterados são salvos.
pi-trust-always-title = Confiar nos projetos por padrão?
pi-trust-always-body = O Pi confiará em projetos sem decisão aplicável, carregará configurações e executará extensões. Decisões explícitas e extensões de confiança continuam prioritárias.
pi-telemetry-env-on = PI_TELEMETRY substitui esta preferência: ativado
pi-telemetry-env-off = PI_TELEMETRY substitui esta preferência: desativado
pi-codemode-help = As configurações de codemode requerem a extensão integrada codemode e a ferramenta codemode ativadas.
pi-thinking-budget-help = Aplica-se apenas a provedores e modelos com suporte a orçamentos de tokens.
pi-cache-warming-help = Solicitações de pré-aquecimento geram consumo.
pi-telemetry-help = Controla a telemetria de instalação, não as atualizações nem todas as análises.
pi-provider-retry-help = Pi recomenda manter 0.
pi-trust-always-confirm = Confiar por padrão
pi-choice-ask = Perguntar
pi-choice-always = Sempre confiar
pi-choice-never = Nunca confiar
pi-choice-codemode-on = Ferramentas diretas e Codemode
pi-choice-codemode-only = Somente Codemode
pi-choice-streaming = Durante a transmissão
pi-choice-idle = Também em repouso
pi-choice-auto = Automático

pi-thinking-budgets = Orçamentos de raciocínio (tokens)
pi-model-unavailable-short = Indisponível
pi-models-unavailable = Não foi possível carregar a lista de modelos
pi-map-model = Modelo
pi-map-reserve = Tokens reservados
pi-map-keep = Tokens recentes
pi-map-token-action = { $field }: { $action }
pi-tools-add = Adicionar
pi-tools-custom = Personalizado…
pi-tool-remove = Remover { $tool }
pi-tools-preview = Ao iniciar: { $tools }
pi-npm-invalid = Digite um comando com aspas fechadas e o primeiro argumento não vazio.
pi-timeout-off = Desativado
pi-npm-help = As aspas do shell preservam espaços e argumentos vazios.
pi-budget-input = Orçamento de raciocínio { $level } (tokens)

pi-group-resource-paths = Caminhos de recursos
pi-field-resource-extensions = Extensões
pi-field-resource-skills = Habilidades
pi-field-resource-prompts = Prompts
pi-field-resource-themes = Temas
pi-resource-paths-help = Entradas originais do arquivo deste escopo, em ordem.
pi-resource-unsupported = Formato não compatível · somente leitura
pi-resource-absent = Chave ausente
pi-resource-empty = Array vazio []
pi-resource-up = Mover para cima
pi-resource-down = Mover para baixo
pi-resource-remove = Remover entrada
pi-resource-add = Adicionar
pi-resource-clear = Esvaziar array []
pi-resource-remove-key = Remover chave
pi-resource-entry-actions = Ações da entrada

# Pi configuration files
pi-files-models = Modelos e provedores
pi-files-mcp = MCP
pi-files-startup-only = O Pi lê este arquivo ao iniciar uma nova sessão. As sessões existentes não são recarregadas.
pi-files-global-only = Este arquivo é apenas global. Selecione o escopo global para editá-lo.
pi-files-comments = Salvar remove os comentários do arquivo.
pi-files-add = Adicionar…
pi-files-edit = Editar…
pi-files-delete = Excluir
pi-files-override = Substituição
pi-files-definition = Definição completa
pi-files-disabled = Desativado
pi-files-duplicate = Este nome entra em conflito com uma entrada existente.
pi-files-invalid = Não foi possível ler ou salvar esta entrada. Verifique os campos e o arquivo de configuração.
pi-files-secret-set = Definido · manter
pi-files-secret-keep = Manter
pi-files-secret-replace = Substituir por novo valor
pi-files-secret-remove = Remover
pi-files-name = Nome
pi-files-key = Chave
pi-files-model = Modelo
pi-files-add-model = Adicionar modelo
pi-files-on = Ativado
pi-files-off = Desativado

# Structured configuration editor
pi-files-label-name = Nome de exibição
pi-files-label-id = ID do modelo
pi-files-label-baseUrl = URL base
pi-files-label-api = API
pi-files-label-apiKey = Chave de API
pi-files-label-authHeader = Cabeçalho de autorização
pi-files-label-oauth = OAuth
pi-files-label-compat = Compatibilidade
pi-files-label-models = Modelos
pi-files-label-modelOverrides = Substituições de modelos
pi-files-label-enabled = Ativado
pi-files-label-exposure = Exposição
pi-files-label-type = Transporte
pi-files-label-description = Descrição
pi-files-label-command = Comando
pi-files-label-url = URL
pi-files-label-cwd = Diretório de trabalho
pi-files-label-timeout = Tempo limite
pi-files-label-toolExposure = Exposição de ferramentas
pi-files-label-args = Argumentos
pi-files-label-env = Variáveis de ambiente
pi-files-label-headers = Cabeçalhos
pi-files-label-clientId = ID do cliente
pi-files-label-clientSecret = Segredo do cliente
pi-files-label-callbackPort = Porta de retorno
pi-files-label-callbackUrl = URL de retorno
pi-files-label-scope = Permissões
pi-files-label-clientName = Nome do cliente
pi-files-label-clientRegistration = Registro do cliente
pi-files-label-authServerMetadataUrl = URL de metadados de autorização
pi-files-label-provider = Provedor
pi-files-label-reasoning = Raciocínio
pi-files-label-contextWindow = Janela de contexto
pi-files-label-maxTokens = Tokens máximos de saída
pi-files-label-input = Tipos de entrada
pi-files-label-cost = Custo
pi-files-label-thinkingLevelMap = Mapa de níveis de raciocínio
pi-files-label-inputLimits = Limites de entrada
pi-files-label-promptCache = Cache de prompts
pi-files-label-samplingParams = Parâmetros de amostragem
pi-files-label-samplingParamsByThinkingLevel = Amostragem por nível de raciocínio
pi-files-label-autoEnableCodemode = Ativar Codemode automaticamente
pi-files-providers = Provedores
pi-files-servers = Servidores MCP
pi-files-automation = Codemode
pi-files-empty = Nenhuma entrada
pi-files-basic = Informações básicas
pi-files-connection = Conexão
pi-files-exposure-section = Exposição
pi-files-authentication = Autenticação
pi-files-advanced = Avançado
pi-files-back = Voltar
pi-files-stage = Preparar alterações
pi-files-secret-present = Definido
pi-files-add-value = Novo valor
pi-files-confirm-add = Adicionar
pi-files-definition-kind = Definição
pi-files-provider-summary =
    { $models ->
        [one] { $models } modelo
       *[other] { $models } modelos
    } · { $overrides ->
        [one] { $overrides } substituição
       *[other] { $overrides } substituições
    }

# Pi provider authentication
pi-auth-title = Autenticação
pi-auth-help = As credenciais ficam no auth.json do Pi. As alterações entram em vigor por completo em novas sessões. O Gupi não reconecta nem sincroniza as listas de modelos de sessões existentes.
pi-auth-add = Adicionar chave API…
pi-auth-replace = Substituir chave API…
pi-auth-api-key = Chave API
pi-auth-oauth = OAuth
pi-auth-unknown = Não reconhecido
pi-auth-missing = Nenhuma credencial armazenada
pi-auth-set = Já definida
pi-auth-empty = Nenhum provedor armazenado. Adicione uma chave API para começar.
pi-auth-provider = ID do provedor
pi-auth-key-placeholder = Digite uma nova chave API
pi-auth-saving = Salvando…
pi-auth-candidates = Escolher provedor
pi-auth-check = Verificar configuração
pi-auth-checking = Verificando configuração
pi-auth-ready = O Pi encontrou uma configuração de credenciais utilizável. Isso não valida o token.
pi-auth-not-ready = O Pi não encontrou uma configuração de credenciais utilizável.
pi-auth-invalid = O Pi informou uma configuração inválida.
pi-auth-check-failed = Não foi possível verificar a configuração.
pi-auth-provider-not-found = Provedor não encontrado.
pi-auth-not-configured = Credenciais não configuradas.
pi-auth-not-available = Credenciais indisponíveis.
pi-auth-invalid-state = O Pi não conseguiu ler o estado de autenticação.
pi-auth-copy-login = Copiar comando de login
pi-auth-login-help = Comando copiado. Execute-o no terminal do Pi para entrar novamente.
pi-auth-oauth-help = Somente registro local. O Pi pode tentar renovar as credenciais ao usá-las. Entre novamente se necessário.
pi-auth-expired = O prazo de validade registrado passou
pi-auth-expires = Validade registrada: { $time }
pi-auth-remove = Remover credenciais…
pi-auth-logout = Sair…
pi-auth-remove-title = Remover credenciais de “{ $provider }”?
pi-auth-logout-title = Sair de “{ $provider }”?
pi-auth-remove-help = Somente as credenciais locais serão excluídas. Os tokens do servidor não serão revogados. Variáveis de ambiente ou apiKey em models.json ainda podem autenticar.
pi-auth-remove-env = Os valores de ambiente e configuração do provedor também serão removidos.
pi-auth-remove-confirm = Remover
pi-auth-logout-confirm = Sair
pi-auth-replace-title = Substituir credenciais de “{ $provider }”?
pi-auth-replace-help = Toda a credencial armazenada, incluindo tokens e campos desconhecidos, será substituída por uma chave API.
pi-auth-replace-confirm = Substituir
pi-auth-read-error = Não foi possível ler auth.json.
pi-auth-parse-error = auth.json deve conter um objeto JSON válido. A edição está desativada.
pi-auth-busy = auth.json está ocupado. Tente novamente.
pi-auth-conflict = Este provedor mudou no disco. Recarregue e tente novamente.
pi-auth-write-error = Não foi possível gravar auth.json. Recarregue para verificar o estado atual.
pi-auth-input-error = Escolha um provedor ou informe um ID não vazio em uma única linha e uma chave de API.
pi-auth-login-select-help = Comando copiado. Execute /login no terminal do Pi e escolha o provedor.

# Authentication and model provider settings
pi-files-auth-stored = Credenciais salvas em Autenticação
pi-files-manage-auth = Gerenciar em Autenticação
pi-files-api-key-auth-help = Se houver credenciais salvas em Autenticação, o Pi não recorre a este apiKey. Credenciais salvas não garantem uma autenticação válida.
pi-auth-models-help = As credenciais salvas afetam o uso de apiKey em models.json. O Pi autentica de acordo com as regras do provedor.
pi-auth-edit-models = Editar em Modelos e provedores

pi-provider-empty-id = ⟨ID vazio⟩
pi-auth-check-unavailable = O Pi não pode verificar este ID de provedor.

settings-skill-name-help = Nome da pasta. O Pi recomenda minúsculas, dígitos e hífens simples, com até 64 caracteres.

settings-skill-name-warning = Este nome não segue as recomendações do Pi; a criação continua permitida. O campo name em SKILL.md não é validado aqui.

settings-prompt-name-help = Usado como /nome. Espaços em branco não são permitidos.

settings-prompt-invalid-name = Use um nome de arquivo válido sem espaços em branco nem separadores de caminho.

shortcut-add-title = Adicionar tarefa de modelo

shortcut-edit-title = Editar tarefa de modelo

shortcut-options-failed = Não foi possível carregar modelos ou suas opções. Verifique a conexão com o Pi e tente novamente.

pi-auth-row-action = { $provider }: { $action }

pi-auth-add-title = Adicionar chave de API

pi-auth-replace-editor-title = Substituir chave de API

temporary-clean-title = Limpar diretórios de trabalho liberados?

settings-package-remove-title = Remover “{ $name }”?

settings-resource-delete-title = Mover “{ $name }” para a lixeira?

shortcut-delete-title = Excluir a tarefa de modelo “{ $name }”?

settings-key-control-label = { $command }: { $binding }
settings-key-control-recording = { $command }: { $binding } — { $state }

# MCP CLI login and last-check results
pi-mcp-help = Estas ações usam o MCP integrado do Pi. Extensões podem ter outros estados de sessão. Serviços com auth.provider podem exigir login aqui e funcionar nas sessões.
pi-mcp-reconnect = Para carregar toda a configuração MCP salva em uma sessão ativa, escolha Reconectar no menu da conversa. Novas sessões a carregam automaticamente.
pi-mcp-global-cwd = A verificação global usa uma pasta temporária vazia; caminhos relativos podem funcionar de forma diferente nas sessões.
pi-mcp-save-first = Salve ou descarte as alterações primeiro
pi-mcp-check = Verificar conexão
pi-mcp-running = Em andamento…
pi-mcp-last-check = Última verificação { $time }
pi-mcp-config-error = A configuração contém erros
pi-mcp-untrusted = Projeto não confiável; o Pi usa apenas a configuração global
pi-mcp-resources = Recursos disponíveis
pi-mcp-connected = { $count ->
    [one] Conectado ({ $count } ferramenta)
   *[other] Conectado ({ $count } ferramentas)
    }
pi-mcp-needs-auth = Login necessário
pi-mcp-connection-failed = Falha na conexão
pi-mcp-disconnected = Desconectado
pi-mcp-not-checked = Não verificado
pi-mcp-unsupported-name = O Pi não permite login ou logout com este nome pela CLI
pi-mcp-login = Entrar
pi-mcp-logout = Sair
pi-mcp-login-title = Entrar no servidor MCP “{ $name }”
pi-mcp-logout-title = Sair do servidor MCP “{ $name }”?
pi-mcp-login-help = Se necessário, o Pi abre um navegador. Conclua o login nele.
pi-mcp-logout-help = Remove as credenciais locais sem revogar a autorização do servidor nem desconectar imediatamente as sessões ativas. Reconecte essas sessões para atualizar as conexões.
pi-mcp-login-terminal = Se nenhum navegador aparecer, cancele e execute pi mcp login -- { $name } em um terminal.
pi-mcp-completed = Comando concluído
pi-mcp-cancelled = Cancelado
pi-mcp-timeout = Tempo esgotado; resultados incompletos
pi-mcp-login-failed = Falha no login. As credenciais podem ter sido salvas antes da falha de conexão. Verifique a conexão.
pi-mcp-failed = Falha na operação
pi-mcp-close = Fechar
pi-mcp-scope-project = Projeto
pi-mcp-disabled = Desativado
pi-mcp-check-failed = Falha na verificação
pi-mcp-check-timeout = Tempo de verificação esgotado; resultados incompletos

workspace-changes = Alterações
workspace-show-turn-files = Mostrar arquivos deste turno
workspace-hide-turn-files = Ocultar arquivos deste turno
workspace-latest-changes = Alterações do último turno
workspace-git-changes = Alterações do Git
workspace-close-tab = Fechar aba
workspace-close-others = Fechar outras abas
workspace-close-right = Fechar abas à direita
workspace-out-of-scope = Esta resposta está fora do escopo atual.
workspace-net-zero = Todas as alterações desta resposta se anularam.
workspace-open-file = Abrir na aba Arquivos
workspace-next-operations = Próximas operações
workspace-open-change = Abrir { $path } no espaço de trabalho

history-open = Abrir histórico da conversa
history-peek = Ver histórico temporariamente
history-close = Fechar histórico da conversa
workspace-return = Voltar ao espaço de trabalho
history-panel-title = Histórico
history-panel-options = Opções do histórico
workspace-view-changes = Ver alterações

workspace-new-tab = Nova aba
workspace-all-tabs = Todas as abas
workspace-tools = Ferramentas
workspace-recent = Recentes
workspace-no-changes = Esta conversa ainda não tem alterações.
workspace-recent-unavailable = Estas alterações não estão disponíveis no escopo atual.
workspace-just-now = Agora mesmo
workspace-minutes-ago = Há { $count } min
workspace-maximize = Maximizar espaço de trabalho
workspace-restore = Restaurar espaço de trabalho

# Direct Shell command output
shell-title = Shell
shell-running = Comando em execução
shell-stopping = Parando comando
shell-stop = Parar comando
shell-cancelled = Cancelado
shell-exit-code = Código de saída { $code }
shell-completed = Concluído · estado de saída indisponível
shell-excluded = Não incluído no contexto do modelo
shell-show-all = Mostrar toda a saída
shell-show-less = Mostrar menos saída
shell-open-full-output = Abrir saída completa
shell-display-truncated = Apenas a saída mais recente é exibida.

titlebar-git-branch = Branch Git: { $name }
titlebar-git-detached = HEAD destacado: { $name }

# Diff reader
diff-worktree = Git
diff-unstaged = Não preparadas
diff-staged = Preparadas
diff-untracked = Não rastreadas
diff-filter = Filtrar caminhos…
diff-previous-file = Arquivo anterior
diff-next-file = Próximo arquivo
diff-unified = Unificado
diff-split = Lado a lado
diff-wrap = Quebra de linha
diff-actions = Ações do arquivo
diff-word = Diferenças por palavra
diff-context = Todas as linhas sem alterações
diff-expand-file = Expandir este arquivo
diff-copy-path = Copiar caminho do arquivo
diff-copy-patch = Copiar patch
diff-copy-content = Copiar texto completo do arquivo
diff-external = Abrir no editor externo
diff-refresh = Atualizar alterações do Git
diff-show-git-list = Mostrar lista de alterações do Git
diff-hide-git-list = Ocultar lista de alterações do Git
diff-refresh-failed = Não foi possível atualizar as alterações. Os resultados anteriores podem estar desatualizados.
diff-loading = Carregando alterações…
diff-not-repository = Esta pasta não está em uma árvore de trabalho Git
diff-empty = Sem alterações
diff-no-results = Nenhum arquivo correspondente
diff-retry = Tentar novamente
diff-recorded-context = Alterações desta execução · somente contexto registrado
diff-added = Adicionado
diff-deleted = Excluído
diff-modified = Modificado
diff-conflict = Conflito · somente leitura
diff-special = Arquivo especial · somente leitura
diff-binary = Arquivo binário
diff-too-large = Este arquivo excede os limites do leitor de texto
diff-git-unavailable = Git está indisponível. Instale o Git e atualize.
diff-files = Arquivos
diff-conflicts = Conflitos
diff-direction-staged = HEAD → índice
diff-direction-unstaged = Índice → árvore de trabalho
diff-direction-untracked = Vazio → árvore de trabalho
diff-updating = Atualizando a versão anterior…
diff-collapse-file = Recolher este arquivo
diff-update-failed = Não foi possível atualizar esta versão
diff-reading-options = Opções de leitura
diff-reading-options-narrow = Opções de leitura: a área é estreita demais para a visão lado a lado; ampliá-la restaura a visão preferida
diff-view = Visão
diff-display = Exibição
diff-list-view = Lista
diff-tree-view = Árvore
diff-stats-incomplete = Estatísticas incompletas

workspace-back-conversation = Voltar à conversa
workspace-back-content = Voltar ao conteúdo
workspace-open = Abrir espaço de trabalho
workspace-close = Fechar espaço de trabalho

diff-invalid-path = O nome do arquivo não é UTF-8 válido e não pode ser lido
diff-no-text-changes = Nenhuma alteração de texto

resource-open-failed = Não foi possível abrir o arquivo. Ele pode não existir mais ou não haver um aplicativo disponível.
link-not-opened = Não é possível abrir esse tipo de link aqui.
resource-shown-runnable = O Gupi mostrou { $name } na pasta porque o arquivo pode executar programas.

diff-conflict-label = Conflito
diff-read-failed = Não foi possível ler as alterações. Tente novamente.

# Conversation navigation
conversation-navigation-jump = Ir para a mensagem do usuário { $number }: { $question }
conversation-navigation-current = Intervalo atual. Ir para a mensagem do usuário { $number }: { $question }
conversation-navigation-no-text = Sem conteúdo de texto

error-technical-details = Detalhes técnicos
conversation-load-failed = Não foi possível carregar o conteúdo da conversa.
conversation-refresh-failed = Não foi possível atualizar o conteúdo da conversa. O conteúdo exibido pode estar desatualizado.
history-load-failed = Não foi possível carregar o histórico da conversa.
history-refresh-failed = Não foi possível atualizar o histórico da conversa. O histórico exibido pode estar desatualizado.
conversation-runtime-failed = Ocorreu um problema durante a execução do Pi.
conversation-storage-failed = Não foi possível acessar os dados locais das conversas. Veja os detalhes e verifique o local e as permissões dos arquivos.
conversation-workspace-unsaved = Não foi possível salvar os rascunhos não enviados
conversation-workspace-corrupt = O arquivo conversations.toml está corrompido. Depois de fazer o backup, o Gupi salvará os rascunhos em um novo arquivo.
conversation-workspace-inaccessible = O Gupi não conseguiu ler ou fazer backup de conversations.toml. Verifique as permissões do arquivo e da pasta.
conversation-workspace-recover = Fazer backup e redefinir
conversation-workspace-backup-title = Backup de conversations.toml concluído
conversation-workspace-backup-message = O arquivo original foi salvo como { $filename }.
composer-model-load-failed = Não foi possível carregar os modelos.
composer-thinking-load-failed = Não foi possível carregar as opções de raciocínio.
composer-model-change-failed = Não foi possível confirmar a alteração do modelo ou do nível de raciocínio.
command-load-failed = Não foi possível carregar os comandos.
resource-files-failed = Não foi possível pesquisar arquivos. Verifique o caminho e pesquise novamente.

quote-in-composer = Citar no campo de mensagem
quote-select-text = Selecione o texto que deseja citar.
quote-select-diff-lines = Selecione números de linha de um só lado da comparação.
quote-composer-unavailable = O rascunho da mensagem normal não pode ser editado agora.
quote-message-title =
    { $role ->
        [user] Usuário — Conteúdo no momento da seleção:
       *[assistant] Assistente — Conteúdo no momento da seleção:
    }
quote-file-title = Arquivo — Conteúdo no momento da seleção: { $path }, linhas { $start }–{ $end }
quote-turn-title = Alterações desta rodada — Conteúdo no momento da seleção: { $path }, { $side ->
        [original] lado original
       *[modified] lado modificado
    }, linhas { $start }–{ $end }
quote-staged-title = Git · Preparado — Conteúdo no momento da seleção: { $path }, { $side ->
        [original] lado original
       *[modified] lado modificado
    }, linhas { $start }–{ $end }
quote-unstaged-title = Git · Não preparado — Conteúdo no momento da seleção: { $path }, { $side ->
        [original] lado original
       *[modified] lado modificado
    }, linhas { $start }–{ $end }
quote-untracked-title = Git · Não rastreado — Conteúdo no momento da seleção: { $path }, { $side ->
        [original] lado original
       *[modified] lado modificado
    }, linhas { $start }–{ $end }
quote-disabled-menu =
    { $reason ->
        [selection] Citar no campo de mensagem — selecione texto
        [diff] Citar no campo de mensagem — selecione linhas de um lado
       *[composer] Citar no campo de mensagem — rascunho indisponível
    }

quote-action = Citar
quote-line-count = { $lines } linhas
quote-more-lines = … mais { $lines } linhas
quote-comment-placeholder = Adicionar comentário (opcional)…
quote-comment-prefix = { "Comentário: " }
quote-message-short =
    { $role ->
        [user] Sua mensagem
       *[assistant] Resposta do assistente
    }
quote-file-short = { $name } · linhas { $start }–{ $end }
quote-diff-short = { $name } · { $side ->
        [original] lado original
       *[modified] lado modificado
    } · { $start }–{ $end } linhas
quote-command-unavailable = Este comando ainda não aceita citações. Reescreva-o como uma mensagem normal ou remova as citações antes de enviar.
quote-invalid-boundary = Antes de enviar, mova a citação para fora do bloco de código, comentário ou outro bloco Markdown que a contém.

quote-count =
    { $count ->
        [one] { $count } citação
       *[other] { $count } citações
    }
quote-selected-text = Texto selecionado:
quote-list-source = { $source }:
quote-user-comment = Comentário do usuário:
quote-edit-comment = Editar comentário
quote-delete-number = Excluir citação { $number }: { $source }
quote-clear = Limpar citações
quote-edit-label = Editar comentário { $number }: { $source }
files-unavailable = Prévia indisponível
files-open-external = Abrir com o aplicativo padrão
image-preview-fit = Ajustar
image-preview-actual-size = Tamanho real

shell-placeholder = Digite um comando para executar
shell-command = Comando Shell
shell-include = Incluir no contexto
shell-context-help = ! inclui a saída no contexto do modelo; !! a exclui. Pressione ! duas vezes ao entrar no Shell para excluí-la. Os comandos não iniciam respostas do modelo.
shell-return-help = Voltar à mensagem; Esc interrompe primeiro as tarefas ativas.
shell-return = Voltar à mensagem
shell-run = Executar
shell-input-running = Comando em execução; pare-o na conversa
shell-history-previous = Comando anterior
shell-history-next = Próximo comando

conversation-input-handled = Enviado à extensão

tool-nested-calls = Chamadas aninhadas
tool-nested-show-all = Mostrar todas as chamadas registradas
tool-nested-recent = Mostrar apenas as últimas 8
tool-nested-incomplete = O registro do Pi está incompleto: chamadas ou argumentos podem ter sido omitidos, ou chamadas podem não ter terminado.
tool-nested-arguments-omitted = O Pi omitiu estes argumentos.
tool-nested-duration = { $milliseconds } ms
tool-trace-duration = Duração de { $milliseconds } milissegundos

pi-settings-newer-edits = As configurações foram salvas, mas há edições mais recentes. Descarte as novas edições da página salva antes de salvar novamente.
pi-settings-refresh-conflict = O arquivo foi alterado externamente. Suas edições locais foram mantidas. Salve para usá-las ou descarte-as.
pi-map-refresh-draft = O mapa local e a entrada inválida foram mantidos. Corrija ou descarte a entrada e recarregue para mesclar as outras chaves.
pi-settings-refresh-rejected = Não foi possível aplicar a atualização. Suas edições foram mantidas.

settings-search = Buscar configurações
settings-search-empty = Nenhuma configuração encontrada
settings-search-empty-description = Nenhuma configuração em { $domain } corresponde a “{ $query }”.
settings-clear-search = Limpar busca

# Owned settings pages
settings-connection-description = Verificar e salvar o executável Pi usado pelo Gupi.
settings-key-table-command = Comando e descrição
settings-key-table-binding = Atalho e ações
settings-pi-current = Conexão atual
settings-pi-saved-connection = Pi salvo
pi-list-item-action = { $action }: { $field }, item { $index }

pi-files-open-file = Abrir { $filename }
settings-key-app-heading = Atalhos no Gupi
settings-key-app-help = Use no Gupi; cada comando informa onde se aplica.
settings-key-launcher-help = Mostrar a janela temporária, mesmo com o Gupi em segundo plano.
settings-theme-preview = Gupi · Prévia do tema

# Conversation tool previews and records
tool-detail-view-record = Ver registro completo…
tool-detail-copy-command = Copiar comando
tool-detail-copy-output = Copiar saída
tool-detail-copy-section = Copiar todo o texto registrado desta seção
tool-preview-first-lines = Início exibido ({ $shown } de { $total } linhas).
tool-preview-last-lines = Fim exibido ({ $shown } de { $total } linhas).
tool-preview-first-fragment = Apenas um trecho do início é exibido.
tool-preview-last-fragment = Apenas um trecho do fim é exibido.
tool-preview-images = Imagens registradas: { $count }
tool-preview-patch = Patch registrado
tool-preview-nested = Chamadas aninhadas registradas: { $count }
tool-preview-nested-failed = Chamadas aninhadas com falha: { $count }
shell-no-output = Sem saída
tool-preview-failed-steps = Etapas com falha: { $count }
