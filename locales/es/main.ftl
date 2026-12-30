app-title = Gupi
menu-settings = Configuración
menu-show-main = Ventana principal
menu-quit = Salir de Gupi
startup-welcome = Te damos la bienvenida a Gupi
temporary-setup-required = Completa la configuración en Ajustes para iniciar una conversación temporal.
startup-checking = Comprobando…
startup-quitting = Terminando las operaciones…
settings-pi-command = Ejecutable de Pi
settings-path-help = Déjalo vacío para buscar pi automáticamente o introduce la ruta absoluta del ejecutable, sin argumentos.
settings-theme = Apariencia
settings-language = Idioma
settings-save-pi = Guardar la ruta de Pi
settings-reload = Volver a cargar
settings-write-current = Guardar en disco los ajustes aplicados (conservar el borrador)
theme-system = Sistema
theme-light = Claro
theme-dark = Oscuro
language-system = Sistema
language-english = English
language-chinese = 简体中文
recovery-config-title = La configuración requiere atención
recovery-startup-title = No se pudo iniciar Gupi
error-instance-startup = Comprueba los permisos de la carpeta de configuración o cierra las otras instancias de Gupi en ejecución y vuelve a intentarlo.
recovery-pi-title = Configurar Pi
recovery-confirm = ¿Continuar? Volver a cargar descartará el borrador solo si se completa correctamente. Antes de restablecer, se hará una copia de seguridad del archivo actual.
recovery-backup = Copia de seguridad
error-config-read = No se pudo leer la configuración. Comprueba la ubicación y los permisos y vuelve a intentarlo.
error-config-parse = La configuración no es válida. Corrige el archivo y vuelve a cargarlo, o haz una copia de seguridad y restablece la configuración.
error-config-validation = Introduce el nombre de un ejecutable o una ruta absoluta a un ejecutable, sin argumentos.
error-config-write = No se pudo guardar. Se conservaron el borrador y los ajustes aplicados. Comprueba el archivo de configuración e inténtalo de nuevo.
error-pi-probe = No se pudo verificar Pi. Comprueba la ruta del ejecutable y su entorno de Node y vuelve a intentarlo.
action-check-pi = Volver a comprobar Pi
action-reset = Hacer una copia de seguridad y restablecer
action-confirm = Confirmar
action-cancel = Cancelar
action-save = Guardar
home-ready = Pi está disponible
home-description = Esta versión ofrece la configuración del entorno y los ajustes de escritorio. La compatibilidad con conversaciones llegará en la siguiente etapa.
action-locate = Mostrar la carpeta de configuración
action-show-in-folder = Mostrar en la carpeta
error-pi-timeout = Pi no terminó la comprobación de versión en 15 segundos.
error-pi-output = Pi devolvió más contenido del permitido para una comprobación de versión.
error-pi-version = Pi terminó con un error o no devolvió una versión válida.
error-log = No se puede escribir el registro. Comprueba la carpeta de registros y sus permisos.

setup-tagline = Tu espacio de escritorio nativo para Pi
setup-intro = Una configuración rápida para empezar.
setup-start = Empezar
setup-language-title = A tu gusto
setup-search-language = Buscar idiomas…
setup-system-language = Idioma del sistema: { $language }
setup-appearance-title = Personaliza la apariencia
setup-color-mode = Modo de color
setup-system-accent = Acento del sistema
setup-pi-title = Conectar Pi
setup-pi-step = Configuración de Pi
setup-pi-help = Comprueba una instalación local de Pi ahora o salta esta página y configúrala más tarde.
setup-check-pi = Comprobar Pi
setup-back = Atrás
setup-next = Continuar
setup-finish = Finalizar configuración
setup-saving = Guardando…
light-themes = Temas claros
dark-themes = Temas oscuros

# Espacio de conversaciones
conversation-new = Nueva conversación
conversation-sidebar = Barra lateral de conversaciones
conversation-history = Historial de conversaciones
conversation-restoring = Restaurando borradores…
conversation-discovering = Buscando conversaciones… { $count } archivos
conversation-read-progress = Leídos { $completed } de { $total } archivos
conversation-refresh-progress = Actualizando { $completed } de { $total } archivos
conversation-project = Elegir carpeta de trabajo
conversation-project-search-placeholder = Buscar proyectos
conversation-project-search-empty = No hay proyectos que coincidan
conversation-open-folder = Abrir carpeta…
conversation-untitled = Conversación sin título
conversation-idle = Inactiva
conversation-loading = Abriendo sesión
conversation-running = En ejecución
conversation-failed = Error que requiere atención
conversation-waiting = Esperando una respuesta
conversation-search = Buscar conversaciones
conversation-refresh = Actualizar conversaciones
conversation-actions = Acciones de sesión
conversation-sidebar-new = Nueva conversación…
conversation-sidebar-projects = Proyectos
conversation-sidebar-refresh = Actualizar el catálogo de conversaciones
conversation-sidebar-project-new = Nueva conversación en este proyecto
conversation-sidebar-project-actions = Acciones del proyecto { $project }
conversation-sidebar-session-actions = Acciones de la conversación { $session }
conversation-sidebar-show-project = Mostrar la carpeta del proyecto
conversation-sidebar-copy-project-path = Copiar la ruta de la carpeta del proyecto
conversation-sidebar-show-session = Mostrar el archivo de sesión
conversation-sidebar-copy-session-path = Copiar la ruta del archivo de sesión
conversation-sidebar-expand-project = Expandir las conversaciones del proyecto
conversation-sidebar-collapse-project = Contraer las conversaciones del proyecto
conversation-sidebar-collapse-keep-current = Contraer las demás conversaciones y conservar la actual
conversation-sidebar-project-unread =
    { $count ->
        [one] Una conversación sin leer
       *[other] { $count } conversaciones sin leer
    }
conversation-show-sidebar = Mostrar barra lateral de conversaciones
conversation-hide-sidebar = Ocultar barra lateral de conversaciones
conversation-scan-failed = No se pudo cargar el catálogo de conversaciones
conversation-search-placeholder = Buscar nombres, mensajes o rutas de proyectos
conversation-search-empty = No hay conversaciones que coincidan
conversation-rename = Cambiar nombre…
conversation-delete = Mover a la papelera
conversation-delete-failed = No se pudo eliminar la conversación. Consulte los detalles antes de volver a intentarlo.
conversation-copy-path = Copiar ruta
conversation-clone = Duplicar conversación
conversation-export = Exportar conversación como HTML…
conversation-exported = Conversación exportada a { $path }
conversation-stop = Detener la generación
conversation-stopping = Deteniendo…
conversation-stop-failed = No se pudo detener la generación.
conversation-close-run = Cerrar ejecución
conversation-show-less = Contraer la lista
conversation-show-more = Mostrar { $count } más
conversation-continue = Continuar desde aquí
conversation-fork = Crear una bifurcación desde aquí
conversation-preview = Vista previa de otra rama
conversation-return-current = Volver a la rama actual
conversation-welcome = Iniciar una conversación
conversation-welcome-project = ¿Qué quieres hacer en { $project }?
conversation-empty-history = Aún no hay mensajes en esta conversación.
conversation-bottom = Ir al final
conversation-copy = Copiar
conversation-compaction = Resumen de compactación del contexto
conversation-branch-summary = Resumen de la rama
conversation-working = Procesando…
conversation-process = Ver proceso
conversation-details = Mostrar u ocultar detalles
tool-detail-offset = Línea inicial:
tool-detail-line-limit = Límite de líneas solicitado:
tool-detail-timeout = Tiempo de espera (segundos):
tool-detail-output = Salida
tool-detail-input = Entrada
tool-detail-additional = Información adicional
tool-detail-error = Error
tool-detail-glob = Patrón de archivos:
tool-detail-ignore-case = Ignorar mayúsculas y minúsculas:
tool-detail-literal = Búsqueda literal:
tool-detail-context = Líneas de contexto:
tool-detail-result-limit = Límite de resultados solicitado:
tool-detail-old-text = Texto original solicitado
tool-detail-new-text = Texto de reemplazo solicitado
tool-detail-truncated = Pi truncó esta salida; el contenido mostrado no es el resultado completo.
tool-detail-lines-truncated = Pi acortó algunas líneas de resultados.
tool-detail-match-limit = Se alcanzó el límite de coincidencias:
tool-detail-results-limited = Se alcanzó el límite de resultados:
tool-detail-entries-limited = Se alcanzó el límite de entradas del directorio:
tool-detail-full-output = Archivo con la salida completa:
tool-detail-full-output-error = No se pudo guardar la salida completa.
tool-detail-image-unavailable = No se puede mostrar esta imagen.
conversation-role-user = Mensaje del usuario
conversation-role-assistant = Mensaje del asistente
conversation-role-tool = Resultado de la herramienta
conversation-event = Evento de sesión
conversation-close-history = Cerrar el historial de conversaciones
conversation-source = Mostrar el archivo de origen de la sesión
conversation-reconnect = Volver a conectar
conversation-interrupted = Ejecución detenida; se conserva el contenido existente.
conversation-no = No
conversation-submit = Enviar
conversation-input = Escribe un mensaje
composer-placeholder = Mensaje — / para comandos, @ para archivos
conversation-model = Modelo
conversation-load-options = Conecta con Pi para cargar modelos
conversation-thinking = Nivel de razonamiento
conversation-unknown = No disponible
conversation-context = Contexto de la rama de ejecución actual
conversation-auto-compaction = Compactación automática
conversation-on = Activado
conversation-off = Desactivado
conversation-tokens = Total de entrada y salida
conversation-cache = Total leído y escrito en caché
conversation-cache-hit = Tasa de aciertos de caché reciente
conversation-cost = Coste indicado por Pi
conversation-statistics = Estadísticas de uso
conversation-send = Enviar (Intro); Alt+Intro añade una tarea de seguimiento
conversation-sending = Enviando…
conversation-graph-current = Actual
conversation-graph-preview = Vista previa
conversation-graph-left = Mostrar las ramas de la izquierda (o desplázate horizontalmente)
conversation-graph-right = Mostrar las ramas de la derecha (o desplázate horizontalmente)
conversation-graph-reveal = Mostrar la selección
conversation-graph-column = Grafo
conversation-graph-message = Mensaje
conversation-catalog-empty = Aún no hay conversaciones

conversation-thinking-content = Razonamiento
conversation-thinking-running = Pensando…
conversation-tool-group = Llamadas a herramientas ({ $count })
conversation-tool-group-read = Lecturas de archivos ({ $count })
conversation-tool-group-bash = Comandos ({ $count })
conversation-tool-group-search = Búsquedas en el proyecto ({ $count })
conversation-tool-group-edit = Cambios en archivos ({ $count })
conversation-tool-line = { $action } { $summary }
conversation-tool-action-read =
    { $state ->
        [running] Leyendo
        [complete] Leído
        [failed] No se pudo leer
        *[unfinished] Lectura sin terminar
    }
conversation-tool-action-write =
    { $state ->
        [running] Escribiendo
        [complete] Escrito
        [failed] No se pudo escribir
        *[unfinished] Escritura sin terminar
    }
conversation-tool-action-edit =
    { $state ->
        [running] Editando
        [complete] Editado
        [failed] No se pudo editar
        *[unfinished] Edición sin terminar
    }
conversation-tool-action-bash =
    { $state ->
        [running] Ejecutando
        [complete] Ejecutado
        [failed] Falló el comando
        *[unfinished] Comando sin terminar
    }
conversation-tool-action-search =
    { $state ->
        [running] Buscando texto
        [complete] Búsqueda de texto completada
        [failed] Falló la búsqueda de texto
        *[unfinished] Búsqueda de texto sin terminar
    }
conversation-tool-action-find =
    { $state ->
        [running] Buscando archivos
        [complete] Búsqueda de archivos completada
        [failed] Falló la búsqueda de archivos
        *[unfinished] Búsqueda de archivos sin terminar
    }
conversation-tool-action-list =
    { $state ->
        [running] Listando directorio
        [complete] Directorio listado
        [failed] No se pudo listar el directorio
        *[unfinished] Listado de directorio sin terminar
    }
conversation-tool-action-other =
    { $state ->
        [running] Llamando a { $name }
        [complete] Se llamó a { $name }
        [failed] No se pudo llamar a { $name }
        *[unfinished] Llamada sin terminar
    }

conversation-processed = Procesado durante { $duration }
conversation-processed-failed = Falló después de { $duration }
conversation-processed-stopped = Detenido después de { $duration }
conversation-copied = Copiado
conversation-copy-failed = No se pudo copiar. Inténtalo de nuevo.
conversation-usage-title = Uso de la solicitud
conversation-usage-model = Modelo
conversation-usage-request-model = Modelo solicitado
conversation-usage-response-model = Modelo de respuesta
conversation-usage-response-indicator = Respuesta { $model }
conversation-usage-provider = Proveedor
conversation-usage-input = Tokens de entrada
conversation-usage-output = Tokens de salida
conversation-usage-cache-read = Tokens leídos de la caché
conversation-usage-cache-write = Tokens escritos en la caché
conversation-usage-total = Tokens totales
conversation-usage-cost = Coste

composer-context-used = Tokens usados
composer-context-limit = Capacidad del contexto
composer-context-percent = Contexto usado
composer-token-input = Tokens de entrada totales
composer-token-output = Tokens de salida totales
composer-token-cache-read = Tokens leídos de la caché totales
composer-token-cache-write = Tokens escritos en la caché totales
composer-token-usage = Uso de tokens de la sesión

conversation-model-search = Buscar modelos…
conversation-model-empty = No hay modelos que coincidan
conversation-thinking-off = Desactivado
conversation-thinking-minimal = Mínimo
conversation-thinking-low = Bajo
conversation-thinking-medium = Medio
conversation-thinking-high = Alto
conversation-thinking-xhigh = Muy alto
conversation-thinking-max = Máximo

conversation-model-reasoning = Razonamiento
conversation-model-vision = Visión

conversation-history-reply = Respuesta del asistente
conversation-history-brief = Breve: mensajes del usuario y respuestas finales
conversation-history-detailed = Detallado: mensajes, herramientas y resúmenes
conversation-history-progress = Progreso del asistente
conversation-history-thinking = Razonamiento
conversation-history-calls = Llamadas a herramientas
conversation-history-failed = La ejecución falló
conversation-history-stopped = Interrumpida
conversation-history-empty = Respuesta sin texto
composer-model-thinking = Modelo y nivel de razonamiento
composer-model-refresh = Volver a cargar modelos y niveles de razonamiento
composer-thinking-unavailable = No compatible
composer-model-loading = Cargando modelos…
composer-thinking-loading = Cargando niveles de razonamiento…
composer-model-confirming = Confirmando los ajustes del modelo…
composer-stats-loading = Cargando uso…
composer-stats-retry = Volver a cargar el uso
conversation-checking-file = Comprobando el archivo de conversación…
conversation-connecting = Conectando con Pi…
conversation-history-loading = Cargando el historial de conversaciones…
conversation-history-refreshing = Actualizando el historial de conversaciones…
conversation-fork-options-loading = Cargando opciones de bifurcación…
conversation-fork-options-retry = Volver a cargar las opciones de bifurcación
history-canvas-zoom-in = Acercar
history-canvas-zoom-out = Alejar
history-canvas-fit = Ajustar el árbol (0)
history-canvas-current = Ubicar el nodo de ejecución
history-canvas-expand = Expandir { $count } nodos
history-canvas-collapse = Contraer { $count } nodos de proceso y conservar los marcadores de navegación
history-canvas-empty = No hay nodos del historial para mostrar
history-canvas-help = Árbol de conversación: desplázate o arrastra para moverte, pellizca o usa más/menos para cambiar el zoom, usa las flechas para seleccionar, Intro para obtener una vista previa y E para expandir el siguiente segmento

history-view-tree = Árbol
history-view-list = Lista
history-level-brief = Breve
history-level-detailed = Detallado
history-level-all = Todo
history-level-all-description = Todo: incluye ajustes, etiquetas y registros personalizados
history-scope-all = Todas las ramas
history-scope-branch = Solo esta rama
history-model-change = Cambio de modelo
history-thinking-change = Cambio del nivel de razonamiento
history-session-info = Cambio de información de sesión
history-label-change = Cambio de etiqueta
history-custom-record = Registro personalizado


history-content = Contenido
history-range = Alcance

command-palette = Paleta de comandos
command-focus-input = Enfocar el campo de entrada de la conversación
command-model = Seleccionar modelo y nivel de razonamiento…
command-copy-last-answer = Copiar la última respuesta
command-compact = Compactar contexto
conversation-compacting = Compactando el contexto…
command-history-description = Ver el historial o elegir un mensaje del usuario para crear una bifurcación
command-show-history = Mostrar historial
command-hide-history = Ocultar historial
command-current-session = Sesión actual:
command-unavailable = No disponible en el estado actual
command-target-changed = Esta conversación ya no está disponible. Selecciona otra.
command-scanning = Cargando conversaciones…
command-loading = Cargando comandos de Pi…
command-no-matches = No hay comandos de Pi que coincidan
conversation-reconnect-unconfirmed = No se pudo confirmar que el proceso de Pi haya terminado. Reinicia Gupi antes de volver a conectar.
action-retry = Reintentar

command-search-placeholder = Buscar acciones o introducir un comando
command-empty = No hay comandos de Pi disponibles en esta sesión

command-group-app = Aplicación
command-group-extensions = Comandos de extensiones
command-group-skills = Habilidades
command-group-prompts = Plantillas de instrucciones
command-scope-user = Personal
command-scope-project = Proyecto
command-scope-temporary = Temporal
command-connection-unavailable = Pi no está listo
command-dismiss = Cerrar
command-complete = Completar
command-send-text = Enviar
command-execute = Ejecutar

command-scope-current = Sesión actual

conversation-working-duration = Procesando durante { $duration }
conversation-tool-group-skill = Lecturas de habilidades ({ $count })
conversation-shell-line = { $shell } · { $action } { $summary }
conversation-tool-action-skill =
    { $state ->
        [running] Leyendo la habilidad
        [complete] Habilidad leída
        [failed] No se pudo leer la habilidad
       *[unfinished] Lectura de habilidad sin terminar
    }

# Ajustes unificados
settings-page-general = General
settings-page-pi = Pi
settings-page-keys = Atajos de teclado
settings-page-skills = Habilidades
settings-page-prompts = Instrucciones
settings-page-about = Acerca de
settings-key-reset = Restaurar el valor predeterminado
settings-key-reset-all = Restaurar todos los valores predeterminados
settings-key-reset-all-confirm = ¿Restaurar los atajos predeterminados? Se borrarán todos los atajos personalizados.
settings-key-clear = Borrar atajo
settings-key-cancel = Descartar cambios
settings-key-unbound = Sin atajo asignado
settings-key-recording = Pulsa un atajo o Esc para cancelar
settings-key-conflict = Atajo no válido o en conflicto
settings-key-invalid = Introduce un atajo válido o deja el campo vacío para quitarlo
settings-resource-refresh = Volver a cargar
settings-resource-reload-help = Solo recursos personales. Vuelve a cargar las sesiones existentes manualmente para aplicar los cambios.
settings-resource-working = Procesando…
settings-resource-pi-required = Guarda y comprueba primero un ejecutable de Pi válido en Ajustes de Pi.
settings-resource-invalid-name = Usa un nombre de archivo válido sin separadores de ruta.
settings-resource-register = Añadir localmente
settings-resource-create = Crear
settings-resource-empty = No hay recursos que coincidan.
settings-resource-delete = Mover a la papelera
settings-resource-save = Guardar texto
shortcut-save-task = Guardar
settings-resource-loading = Leyendo texto…
settings-resource-confirm-remove = Solo se mueve el archivo seleccionado a la papelera; se conserva su carpeta.
settings-package-install = Instalar paquete
settings-package-update = Actualizar
settings-package-remove = Quitar
settings-package-source-help = Origen del paquete: npm:nombre, una URL de Git o una ruta local absoluta.
settings-package-extensions = Extensiones { $count }
settings-package-skills = Habilidades { $count }
settings-package-prompts = Plantillas { $count }
settings-package-themes = Temas { $count }
settings-skill-search = Buscar habilidades por nombre, descripción, ruta u origen
settings-skill-collapse = Contraer
settings-resource-edit = Editar…
settings-about-gupi = Versión
settings-about-pi = Versión
settings-about-path = Ruta resuelta
settings-about-status = Estado de la comprobación
settings-about-unavailable = Todavía no está disponible
settings-editor-discard = ¿Descartar los cambios de texto sin guardar?
settings-package-confirm-remove = Quita el paquete del ámbito Pi seleccionado. Se conservan las carpetas de origen locales.
settings-extension-heading = Extensiones independientes
settings-template-heading = Plantillas de comandos
settings-system-heading = Instrucciones del sistema
settings-config-heading = Archivo de configuración
settings-config-open = Abrir archivo de configuración
settings-mode-help = Sigue el sistema para cambiar automáticamente entre temas claros y oscuros.
settings-light-help = Se usa cuando está activo el modo claro.
settings-dark-help = Se usa cuando está activo el modo oscuro.
settings-pi-unsaved = Ruta sin guardar. La comprobación valida la entrada actual sin guardarla.
settings-pi-saved = La ruta actual está guardada. Vuelve a comprobarla para verificar que Pi está disponible.
settings-resource-location = Mostrar ubicación
settings-package-source = Origen del paquete
settings-package-empty = No hay paquetes personales de Pi instalados.
settings-package-resources-empty = No se encontraron recursos declarados en este paquete.
settings-resource-name = Nombre
settings-resource-none = Todavía no hay recursos personales de este tipo.
settings-resource-view = Ver
settings-resource-readonly-badge = Solo lectura
settings-source-personal = Personal
settings-source-external = Externo
settings-system-replace = Reemplazar las instrucciones del sistema predeterminadas
settings-system-replace-help = Reemplaza por completo las instrucciones del sistema predeterminadas de Pi.
settings-system-append = Añadir instrucciones personales
settings-system-append-help = Conserva las instrucciones del sistema predeterminadas y añade estas instrucciones.
settings-resource-success = Se completó la operación en «{ $target }». Vuelve a cargar las sesiones existentes manualmente.
settings-resource-failed = La operación en «{ $target }» falló.
settings-about-help = Muestra el resultado más reciente de la comprobación de la ruta guardada. Abre los ajustes de Pi para volver a comprobarla.
settings-key-reveal-session = Mostrar archivo de sesión

settings-key-group-app = Aplicación
settings-key-group-conversation = Conversación
settings-key-group-files = Archivos de sesión

settings-package-kind-extensions = Extensiones
settings-package-kind-skills = Habilidades
settings-package-kind-themes = Temas
settings-package-kind-prompts = Plantillas

settings-template-search = Buscar plantillas por nombre, descripción u origen
settings-template-collapse = Contraer vista previa

temporary-title = Conversaciones temporales
attachment-add = Adjuntar archivos
attachment-remove = Quitar archivo adjunto
attachment-file = Archivo
attachment-clipboard = Imagen del portapapeles
image-preview-close = Cerrar vista previa
image-preview-open = Abrir vista previa de la imagen
image-preview-zoom-in = Acercar
image-preview-zoom-out = Alejar
shortcut-global = Atajos globales
shortcut-launcher = Ventana temporal
shortcut-add = Añadir tarea de plantilla…
shortcut-edit = Editar tarea de plantilla…
shortcut-delete = Eliminar tarea de plantilla
shortcut-name = Nombre
shortcut-template = Plantilla de comando
shortcut-source = Origen de entrada
shortcut-selection = Texto seleccionado
shortcut-clipboard = Portapapeles
shortcut-fallback = Texto seleccionado; si no, portapapeles
shortcut-model = Modelo
shortcut-thinking = Nivel de razonamiento
shortcut-default-model = Modelo predeterminado de Pi
shortcut-default-thinking = Nivel de razonamiento predeterminado de Pi
shortcut-personal = Personal
shortcut-template-required = Selecciona una plantilla de comando.
shortcut-reload-options = Volver a cargar opciones
temporary-prewarm = Precalentar conversaciones temporales
temporary-prewarm-help = Mantener un proceso Pi preparado en segundo plano para iniciar antes las conversaciones temporales. En las mediciones usa unos 60 MB de memoria, según las extensiones, y adelanta su inicialización, la actualización del estado de inicio de sesión y las solicitudes de red.
temporary-clean-released = Espacios de trabajo liberados
temporary-clean = Limpiar
temporary-clean-help = Mueve a la papelera los espacios de trabajo temporales liberados. Las conversaciones activas se conservan.
temporary-cleaned = Espacios de trabajo movidos a la papelera
shortcut-tasks = Tareas de plantilla

shortcut-select-template = Elegir una plantilla de instrucciones

temporary-search-placeholder = Buscar conversaciones temporales
temporary-search-empty = No hay conversaciones temporales que coincidan
temporary-toggle-input = Cambiar campo de entrada
temporary-hide = Ocultar
session-search-open = Abrir conversación

temporary-actions = Acciones
temporary-paste-answer = Pegar la última respuesta
temporary-reveal-workspace = Mostrar carpeta de trabajo
temporary-search-actions = Buscar acciones…
temporary-switch-session = Cambiar de conversación temporal
temporary-paste-failed = Se copió la respuesta. No se pudo pegar automáticamente. Comprueba el permiso de Accesibilidad y la aplicación de destino, o pégala manualmente.
temporary-session-1 = Cambiar a la conversación temporal 1
temporary-session-2 = Cambiar a la conversación temporal 2
temporary-session-3 = Cambiar a la conversación temporal 3
temporary-session-4 = Cambiar a la conversación temporal 4
temporary-session-5 = Cambiar a la conversación temporal 5
temporary-session-6 = Cambiar a la conversación temporal 6
temporary-session-7 = Cambiar a la conversación temporal 7
temporary-session-8 = Cambiar a la conversación temporal 8
temporary-session-9 = Cambiar a la última conversación temporal
temporary-send = Enviar
temporary-trash = Mover la conversación temporal a la papelera
settings-key-stop-or-hide = Detener la generación u ocultar la ventana temporal

conversation-queue-title = En cola ({ $count })
conversation-queue-steer = Dirigir el turno actual
conversation-queue-follow-up = Tarea de seguimiento
conversation-queue-restore = Devolver todo el texto en cola al borrador
conversation-queue-clear = Borrar todos los mensajes en cola
conversation-queue-no-text = Mensaje sin texto
conversation-queue-unavailable = El contenido de la cola aún no está disponible
conversation-queue-text-only = Al devolver la cola solo se restaura el texto; no se pueden restaurar las imágenes en cola.

conversation-retry-countdown = Reintento { $attempt }/{ $total } en unos { $seconds } s
conversation-retry-waiting = Reintento { $attempt }/{ $total }: esperando a Pi
conversation-summary-retry-countdown = Reintento del resumen { $attempt }/{ $total } en unos { $seconds } s
conversation-summary-retry-waiting = Reintento del resumen { $attempt }/{ $total }: esperando a Pi

message-details-open = Ver detalles…
message-details-copy-all = Copiar todo
tool-detail-command = Comando
tool-detail-content = Contenido
tool-detail-changes = Cambios

settings-notifications = Notificaciones
settings-notification-help = Las notificaciones del sistema muestran una descripción general. Ábrela para volver a la conversación. El recuento de elementos sin leer se borra cuando la conversación está abierta en primer plano.
settings-notification-waiting = Avisar cuando se necesite una respuesta en segundo plano
settings-notification-failures = Avisar cuando falle una tarea en segundo plano
settings-notification-plugins = Enviar recordatorios de complementos como notificaciones del sistema en segundo plano
settings-notification-attention = Solicitar atención cuando se necesite una respuesta en segundo plano
settings-notification-completion = Notificaciones de respuesta completada
notification-off = Desactivadas
notification-background = Solo en segundo plano
notification-always = Siempre
notification-waiting = Esperando tu respuesta
notification-completed = Tu respuesta está lista
notification-failed = Una tarea requiere atención tras un error
notification-plugin = Recordatorios de complementos
notification-unread = Conversaciones sin leer
notification-running = En ejecución
notification-clear = Borrar recordatorios
notification-session-notices = Avisos de conversación

settings-icon-theme = Icono de la aplicación
settings-icon-theme-help = Cambia el logotipo dentro de la aplicación y el icono del Dock de macOS mientras Gupi está en ejecución. El Finder y la barra de tareas de Windows conservan el icono del paquete.
icon-theme-classic = Clásico
icon-theme-classic-gradient = Clásico con degradado
icon-theme-color = Pi en color
icon-theme-color-gradient = Pi con degradado
icon-theme-pride = Arcoíris
icon-theme-ukraine = Ucrania
icon-theme-ukraine-gradient = Ucrania con degradado

language-traditional-chinese = 繁體中文
language-japanese = 日本語
language-korean = 한국어
language-german = Deutsch
language-french = Français
language-spanish = Español
language-portuguese-brazil = Português (Brasil)
menu-about = Acerca de Gupi
menu-conversation = Conversación
menu-edit = Edición
menu-view = Visualización
menu-window = Ventana
menu-help = Ayuda
menu-services = Servicios
menu-hide = Ocultar Gupi
menu-hide-others = Ocultar otras aplicaciones
menu-show-all = Mostrar todo
menu-undo = Deshacer
menu-redo = Rehacer
menu-cut = Cortar
menu-copy = Copiar
menu-paste = Pegar
menu-select-all = Seleccionar todo
menu-minimize = Minimizar
menu-zoom = Zoom
menu-fullscreen = Alternar pantalla completa
menu-docs = Guía de usuario de Gupi
menu-pi-docs = Documentación de Pi
menu-report-issue = Informar de un problema
menu-logs = Mostrar registros
menu-copy-diagnostics = Copiar diagnóstico
settings-permissions = Permisos del sistema
settings-accessibility-help = Seleccionar texto y pegarlo en otra aplicación puede requerir acceso a Accesibilidad. Activa Gupi en Ajustes del Sistema y vuelve a intentarlo. Si falla el pegado, podrás copiar la respuesta.
settings-accessibility-open = Ajustes de Accesibilidad
settings-notification-permission-help = Si no aparecen las alertas o la insignia del Dock, permite las notificaciones y las insignias de Gupi en Ajustes del Sistema. El permiso se solicita la primera vez que se usa la función.
settings-notification-permission-open = Ajustes de notificaciones
settings-native-language-help = El idioma de la aplicación cambia inmediatamente. Reinicia Gupi para aplicar el cambio a los diálogos del sistema de macOS. Los diálogos del sistema de Windows siguen el idioma para mostrar de Windows.
settings-diagnostics-help = Incluye la versión de la aplicación, la plataforma, el comando de Pi y las ubicaciones de los archivos de configuración y registro. No incluye conversaciones, credenciales ni variables de entorno.

setup-preferences-title = Idioma y apariencia
setup-preferences-step = Idioma y apariencia
setup-appearance-options = Elegir un tema y un icono
setup-pi-install-guide = Instalar Pi
setup-pi-model-guide = Conectar un modelo
setup-desktop-title = Atajos y notificaciones
setup-desktop-step = Atajos y notificaciones
setup-desktop-help = Puedes cambiar estas opciones más tarde en Ajustes.
setup-page-skip = Saltar esta página
setup-skip-all = Usar los valores predeterminados
setup-pi-later = Configurar Pi más tarde
action-open = Abrir

conversation-plugin-message = Mensaje del complemento
conversation-session-info-command = Información de la conversación…
conversation-session-info-title = Información de la conversación
conversation-session-info-identity = Identidad y ubicación
conversation-session-info-name = Conversación
conversation-session-info-id = ID de sesión de Pi
conversation-session-info-directory = Directorio de trabajo
conversation-session-info-file = Archivo de sesión
conversation-session-info-not-saved = Aún no se ha guardado
conversation-session-info-runtime = Configuración de ejecución
conversation-session-info-model = Modelo
conversation-session-info-thinking = Nivel de razonamiento
conversation-session-info-usage = Uso
conversation-session-info-input = Tokens de entrada
conversation-session-info-output = Tokens de salida
conversation-session-info-cache-read = Lecturas de caché
conversation-session-info-cache-write = Escrituras de caché
conversation-session-info-cost = Coste indicado por Pi
conversation-session-info-context = Contexto actual (tokens / ventana / uso)
conversation-session-info-context-value = { $tokens } de { $window } tokens ({ $percent })
conversation-session-info-counts = Estadísticas de la conversación
conversation-session-info-user-messages = Mensajes del usuario
conversation-session-info-assistant-messages = Mensajes del asistente
conversation-session-info-tool-calls = Llamadas a herramientas
conversation-session-info-tool-results = Resultados de herramientas
conversation-session-info-total-messages = Mensajes totales

conversation-find = Buscar en la conversación
conversation-find-placeholder = Buscar en la conversación
conversation-find-count = { $current } de { $total }
conversation-find-previous = Coincidencia anterior (Mayús+Intro)
conversation-find-next = Siguiente coincidencia (Intro)
composer-find = Buscar en el borrador
composer-match-case = Distinguir mayúsculas y minúsculas
composer-replace = Reemplazar
composer-replace-all = Reemplazar todo
conversation-find-close = Cerrar búsqueda (Esc)

# Composer resources
command-select-resource = Insertar en el mensaje
command-group-files = Archivos y carpetas
resource-files-loading = Buscando archivos y carpetas del proyecto…
resource-open-file = Abrir archivo
resource-skill-content = Instrucciones del Skill
resource-template-unreadable = No se puede leer la plantilla de prompt. Vuelve a cargar los recursos e inténtalo de nuevo.
resource-template-unused-files = Esta plantilla no incluye todos los argumentos de los archivos referenciados. Añade los parámetros que faltan (por ejemplo, $ARGUMENTS) o elimina esas referencias antes de enviar.
resource-search-files = Buscar archivos y carpetas del proyecto…
resource-choose-files = Elegir archivos o carpetas…

resource-edit-in-composer = Elige un recurso aquí y edita sus argumentos en el campo del mensaje.
resource-template-unclosed-quote = Cierra las comillas en los argumentos de la plantilla antes de enviar referencias a archivos.

resource-answer-required = Elige una respuesta antes de enviar.

menu-check-updates = Buscar actualizaciones…
updates-title = Actualizaciones
updates-check = Buscar actualizaciones
updates-automatic = Buscar actualizaciones automáticamente
updates-automatic-help = Busca nuevas versiones en GitHub cada hora. Tú decides cuándo descargar.
updates-idle = Comprueba si hay una nueva versión de Gupi.
updates-checking = Buscando actualizaciones
updates-current = Tienes la última versión
updates-unpublished = Aún no se ha publicado una versión estable.
updates-available = Gupi { $version } está disponible
updates-release = Notas de la versión y descargas
updates-install-help = Actualiza con el instalador o gestor de paquetes que usaste para instalar Gupi.
updates-error-network = No se pudieron buscar actualizaciones. Comprueba la conexión e inténtalo de nuevo.
updates-error-rate-limit = Se alcanzó el límite de solicitudes de GitHub. Inténtalo más tarde.
updates-error-response = No se pudo leer la información de la versión. Inténtalo más tarde.

updates-install = Descargar e instalar…
updates-native-progress = Completa la actualización en su ventana.
updates-install-failed = No se pudo completar la actualización. Inténtalo de nuevo o vuelve a abrir Gupi y consulta los registros.
updates-installing = Actualizando a Gupi { $version }
updates-install-failed-title = No se pudo instalar Gupi { $version }
updates-install-failed-help = Puedes seguir usando esta versión. Inténtalo de nuevo o consulta los registros para ver la causa.
updates-restart-help = La instalación guardará los borradores, cerrará las conexiones con Pi y reiniciará Gupi.
updates-show-progress = Ver el progreso de la actualización…

shortcut-screenshot = Captura de pantalla
screenshot-failed = No se pudo capturar la pantalla. Inténtalo de nuevo.
screenshot-permission-required = Se necesita permiso para grabar la pantalla. Autoriza a Gupi en Ajustes del Sistema → Privacidad y seguridad → Grabación de pantalla y vuelve a intentarlo. Si macOS pide reiniciar Gupi, hazlo primero.

# Project files and source preview
files-title = Archivos
files-panel = Área de trabajo
files-close = Cerrar panel
files-refresh = Actualizar la carpeta
files-preview = Vista previa
files-readonly = Solo lectura
files-wrap = Ajustar líneas
files-reload = Volver a cargar el archivo
files-loading = Leyendo…
files-expanded = Expandido
files-collapsed = Contraído
files-incomplete = No se pudieron leer algunas entradas. Reintentar
files-read-failed = No se pudo leer el archivo o la carpeta. Reintentar
files-unsupported = No se puede previsualizar este archivo
files-too-large = Se superó el límite de vista previa (1 MiB o 20.000 líneas)
files-long-line = Líneas largas: resaltado de sintaxis desactivado
files-no-session = Selecciona una conversación para explorar sus archivos

files-actions = Acciones de archivo
files-directory-actions = Acciones de carpeta
files-show-tree = Mostrar el árbol de archivos
files-hide-tree = Ocultar el árbol de archivos
files-copy-path = Copiar ruta
files-reveal = Mostrar en el árbol de archivos
files-close-source = Cerrar archivo
files-focus-source = Enfocar código
files-conversation = Conversación
files-conversation-busy = Conversación, respondiendo
files-view = Vista
files-source = Código

files-link-label = { $name } — enlace simbólico
files-link-directory-label = { $name } — carpeta enlazada, { $state }
files-link-unavailable-label = { $name } — destino del enlace no disponible
files-link-unavailable = Destino del enlace no disponible

# Settings and shortcuts redesign
settings-page-packages = Paquetes
settings-app-language = Idioma de la app
settings-config-location = Ubicación
settings-temporary-storage = Almacenamiento de conversaciones temporales
settings-accessibility = Accesibilidad
settings-open-system-settings = Abrir la configuración del sistema
settings-color-mode-label = Modo
settings-light-help-active = Se usa en el modo claro. En uso ahora.
settings-dark-help-active = Se usa en el modo oscuro. En uso ahora.
settings-icon-theme-help-other = Cambia el logotipo dentro de la app. La barra de tareas y el gestor de archivos mantienen el icono del paquete.
settings-notification-background-heading = Actividad en segundo plano
settings-notification-completion-heading = Respuesta completada
settings-notification-permission-help-windows = Si no aparecen las alertas, permite las notificaciones de Gupi en Configuración de Windows. El permiso se solicita al usar la función por primera vez.
settings-pi-status-ready = Disponible · { $version } · { $path }
settings-pi-draft = Sin guardar
settings-pi-saved-tag = Guardado
settings-diagnostics = Diagnóstico
settings-open-pi = Abrir la configuración de Pi
settings-resource-actions = Más acciones
settings-resource-delete-ellipsis = Mover a la papelera…
settings-resource-from-package = De { $package }
settings-resource-open-package = Mostrar paquete
settings-key-customized = Personalizado
settings-key-customized-only = Solo personalizados
settings-key-group-system = Atajos globales
settings-key-system-help = Estos atajos funcionan mientras Gupi está abierto, incluso si otra app está activa.
settings-key-group-workspace = Espacio de trabajo y archivos
settings-key-reset-all-ellipsis = Restaurar todos los valores predeterminados…
settings-key-confirm = Confirmar
settings-key-unsaved = Sin guardar
settings-key-scope-any-window = Cualquier ventana de Gupi
settings-key-scope-palette = Ventanas principal, temporal y de inicio
settings-key-scope-conversation = Conversaciones en las ventanas principal y temporal
settings-key-scope-messages = Cuando la lista de mensajes tiene el foco
settings-key-scope-stop = Ventana principal: detener · Ventana temporal: ocultar
settings-key-scope-temporary = Ventana temporal
settings-key-scope-temporary-paste = Ventana temporal; Intro solo no actúa en campos de texto
settings-key-search = Buscar atajos
settings-key-search-keystroke = Buscar por teclas
settings-key-search-clear = Borrar búsqueda por teclas
settings-key-sessions = Cambiar a la conversación temporal 1–9
settings-key-sessions-expand = Mostrar todo
settings-key-sessions-collapse = Contraer
settings-key-show-conflict = Mostrar
settings-key-used-by = Ya lo usa «{ $command }» ({ $scope })
settings-key-task-actions = Acciones de la tarea
settings-key-task-description = /{ $template } · { $source }
settings-key-task-enabled = Activar tarea
shortcut-delete-ellipsis = Eliminar tarea de plantilla…

# Package catalog
packages-installed-tab = Instalados
packages-browse-tab = Explorar
packages-search = Buscar paquetes
packages-source-npm = Los resultados provienen de paquetes npm con la palabra clave «pi-package».
packages-directory = Directorio de paquetes de Pi
packages-loading = Cargando…
packages-retry = Reintentar
packages-installed = Instalado
packages-previous = Anterior
packages-next = Siguiente
packages-back = Atrás
packages-latest = Última versión publicada { $version }
packages-publisher = Publicado por { $publisher }
packages-repository = Repositorio
packages-npm = Página de npm
packages-install-source = Origen de instalación
packages-declared = Contenido declarado
packages-undeclared = El paquete no declara su contenido; se mostrará tras instalarlo.
packages-installed-version = { $version } instalada
packages-files-missing = Faltan archivos
packages-trust = Los paquetes ejecutan código con tus permisos.
packages-done = Listo. Recarga las sesiones existentes o inicia una nueva para aplicar el cambio.
packages-failed = Pi informó un error:
packages-install = Instalar
packages-copy-source = Copiar origen de instalación
packages-open-repository = Abrir repositorio
packages-open-npm = Abrir página de npm
packages-problem-network = No se pudo conectar con el registro de npm. Revisa la conexión e inténtalo de nuevo.
packages-problem-rate-limited = El registro de npm está limitando las solicitudes. Inténtalo más tarde.
packages-problem-not-found = No se encontró el paquete.
packages-problem-invalid = El registro de npm devolvió una respuesta inesperada.
settings-package-install-source = Instalar desde un origen…
settings-package-remove-ellipsis = Quitar…

# Package browser layout
packages-source-short = npm · pi-package
packages-page = Página { $page }
packages-page-empty = No hay paquetes coincidentes en esta página.
packages-close = Cerrar detalles
packages-local-unavailable = La información de paquetes locales no está disponible. Actualiza los recursos para habilitar las acciones de paquetes.
packages-refresh-details = Volver a cargar

## Pi settings
settings-domain-label = Área de configuración
settings-domain-gupi = Gupi
settings-domain-pi = Pi
settings-page-connection = Conexión
settings-page-pi-conversation = Conversación
settings-page-pi-network = Red
pi-group-model = Modelo predeterminado
pi-group-context = Contexto
pi-group-queue = Cola de mensajes
pi-group-images = Imágenes
pi-group-proxy = Proxy
pi-group-retry = Reintentos
pi-field-model = Modelo predeterminado
pi-field-model-help = Predeterminado para conversaciones nuevas; el rango puede seleccionar otro modelo inicial.
pi-field-model-auto = Automático
pi-field-model-unavailable = Este modelo no está disponible ahora.
pi-field-thinking = Nivel de razonamiento predeterminado
pi-thinking-unsupported = { $level } (no compatible con este modelo)
pi-field-compaction = Compactación automática
pi-field-reserve = Tokens reservados para la respuesta
pi-field-reserve-help = Tokens que se dejan libres para la respuesta del modelo al compactar.
pi-field-keep = Tokens recientes conservados
pi-field-keep-help = Contexto reciente que la compactación no resume.
pi-field-steering = Mensajes de dirección
pi-field-follow-up = Mensajes de seguimiento
pi-delivery-one = De uno en uno
pi-delivery-all = Todos a la vez
pi-field-auto-resize = Reducir imágenes grandes
pi-field-auto-resize-help = Reduce las imágenes a un máximo de 2000×2000 antes de enviarlas.
pi-field-block-images = No enviar imágenes al modelo
pi-field-proxy = Proxy HTTP
pi-field-proxy-help = Se aplica a las solicitudes de Pi, no a las de Gupi.
pi-edit-in-global = Editar en Global
pi-value-unset = Sin definir
pi-field-retry = Reintento automático
pi-field-max-retries = Máximo de reintentos
pi-field-base-delay = Espera inicial (ms)
pi-field-max-delay = Espera máxima (ms)
pi-source-default = Predeterminado
pi-source-global = Global
pi-source-project = Proyecto
pi-unsaved = Sin guardar
pi-changed-on-disk = Cambió en el archivo después de leerlo.
pi-invalid-count = Introduce un número entero de 0 o más.
pi-menu-inherit = Usar valor global
pi-menu-default = Restaurar valor predeterminado
pi-field-actions = Acciones del campo
pi-scope-global = Global
pi-scope-label = Ámbito de la configuración
pi-trust-untrusted = No es de confianza
pi-trust-untrusted-help = Pi no usará la configuración de este proyecto hasta que confíes en él.
pi-trust-action = Confiar en el proyecto…
pi-trust-title = ¿Confiar en «{ $name }»?
pi-trust-body = Pi cargará la configuración y los recursos de proyecto de esta carpeta, instalará sus paquetes de proyecto y ejecutará sus extensiones de proyecto. Las carpetas superiores no se consideran de confianza.
pi-trust-confirm = Confiar en el proyecto
pi-settings-save = Guardar
pi-settings-discard = Descartar
pi-settings-file-actions = Más acciones
pi-settings-open-file = Abrir settings.json
pi-settings-reload = Volver a cargar
pi-settings-invalid = Corrige los campos marcados antes de guardar.
pi-settings-conflict = Algunos ajustes cambiaron en el archivo después de leerlos. Vuelve a cargar y guarda de nuevo.
pi-settings-locked = Otro proceso está usando el archivo de configuración. Inténtalo de nuevo.
pi-settings-unsaved-title = ¿Guardar la configuración de Pi?
pi-settings-unsaved-body = Tus cambios en la configuración de Pi no se han guardado.
pi-settings-loading = Cargando…
pi-settings-unsupported = Editar la configuración de Pi aquí requiere Pi 1.1.0 o posterior. Instalado: { $version }.
pi-settings-unavailable = Pi no está disponible. Revisa la página Conexión.
pi-models-loading = Cargando modelos…
pi-models-retry = Reintentar
pi-project-settings = Configuración de Pi del proyecto…

pi-scope-choose-folder = Elegir carpeta del proyecto…
pi-scope-choose-folder-action = Elegir
settings-resource-group-project = Este proyecto
settings-resource-group-inherited = Heredado de global
settings-source-project = Este proyecto
settings-resource-same-global = Mismo nombre que en global · prioridad del proyecto
settings-resource-same-project = Mismo nombre que en el proyecto · prioridad del proyecto
settings-resource-not-loaded = No cargado (proyecto sin confianza)
settings-resource-edit-global = Editar en global
settings-resource-none-project = La carpeta .pi de este proyecto aún no tiene ninguno.
settings-system-project-file = Archivo del proyecto
settings-system-uses-global = Usa global
settings-system-use-global = Usar global
settings-system-use-global-title = ¿Volver a usar { $file } global?
settings-system-use-global-body = El archivo del proyecto se mueve a la papelera y Pi vuelve al archivo global.
settings-editor-changed = El archivo cambió después de abrirlo, así que no se guardó. Vuelve a leerlo para descartar estos cambios, o cancela.
settings-editor-reload = Volver a cargar
settings-editor-unsaved-title = ¿Guardar los cambios en { $file }?
settings-editor-unsaved-body = Los cambios de texto aún no se han guardado.

pi-project-settings-folder = Ajustes de Pi del proyecto — { $folder }

packages-install-project = Instalar en el proyecto { $folder }
packages-project-delta = Filtros del paquete global · solo lectura
packages-project-filtered = Filtrado en este proyecto
packages-project-replaced = Reemplazado por el proyecto
packages-project-replaces = Reemplaza el paquete global

settings-resource-disabled = Desactivado
settings-theme-heading = Temas independientes
settings-project-package-empty = No hay paquetes en este proyecto.

pi-model-scope = Rango de modelos
pi-model-scope-help = Las conversaciones nuevas usan el modelo predeterminado si coincide con este rango; si no, el primer modelo coincidente. No limita los modelos seleccionables durante una conversación.
pi-model-scope-add-model = Añadir modelo…
pi-model-scope-add-pattern = Añadir patrón
pi-model-scope-up = Subir
pi-model-scope-down = Bajar
pi-model-scope-delete = Eliminar patrón
pi-model-scope-unrestricted = Sin restricciones
pi-model-scope-unrestricted-project = Sin restricciones (anula el global)
pi-model-scope-blank = Los patrones no pueden estar vacíos.
pi-model-scope-malformed = El valor debe ser una matriz de cadenas. Corrígelo en el archivo de configuración.

conversation-edited-files = { $count ->
    [one] { $count } archivo editado
   *[other] { $count } archivos editados
    }
conversation-edit-write = Escritura
conversation-edit-error = Error
conversation-written-content = Contenido escrito
conversation-edit-operation = Operación { $index }
conversation-edit-more-files = { $count ->
    [one] Mostrar { $count } archivo más
   *[other] Mostrar { $count } archivos más
    }
conversation-edit-less-files = Mostrar menos archivos
conversation-edit-more-operations = { $count ->
    [one] Mostrar { $count } operación más
   *[other] Mostrar { $count } operaciones más
    }
conversation-edit-previous-operations = Operaciones anteriores
conversation-edit-stats-tooltip = Líneas netas añadidas y eliminadas de los parches registrados combinados. Se excluyen las escrituras y los archivos que no se pueden combinar; no es una diferencia completa del espacio de trabajo.
conversation-edit-file-label = { $path } — { $state }
conversation-edit-operation-stats-tooltip = Líneas añadidas y eliminadas en este parche registrado.
conversation-edit-uncombined = No se pudo combinar; se muestran las operaciones

# Advanced Pi settings
settings-page-pi-tools = Herramientas y entorno
pi-group-tools = Herramientas
pi-group-shell = Shell
pi-group-package-command = Gestor de paquetes
pi-group-privacy-trust = Privacidad y confianza
pi-group-advanced = Avanzado
pi-group-provider = Reintentos del proveedor
pi-field-default-tools = Herramientas predeterminadas
pi-field-codemode-mode = Modo de Codemode
pi-field-codemode-budget = Presupuesto de declaraciones
pi-field-shell-path = Ruta del shell
pi-field-shell-prefix = Prefijo del comando
pi-field-npm-command = Comando npm
pi-field-telemetry = Telemetría de instalación
pi-field-project-trust = Confianza predeterminada del proyecto
pi-field-model-thinking = Niveles de razonamiento por modelo
pi-field-model-overrides = Compactación por modelo
pi-field-budget-minimal = Mínimo
pi-field-budget-low = Bajo
pi-field-budget-medium = Medio
pi-field-budget-high = Alto
pi-field-cache-warming = Precalentamiento de caché
pi-field-transport = Transporte
pi-field-http-timeout = Espera inactiva HTTP (ms)
pi-field-websocket-timeout = Espera de conexión WebSocket (ms)
pi-field-provider-timeout = Tiempo de solicitud (ms)
pi-field-provider-retries = Número de reintentos
pi-field-provider-delay = Espera máxima de reintento (ms)
pi-timeout-disabled = Desactivar
pi-tools-startup-help = Las extensiones y MCP pueden activar más herramientas. No es una restricción de seguridad ni una lista en tiempo real.
pi-map-add-model = Añadir modelo
pi-map-remove-local = Quitar ajuste local
pi-model-thinking-help = Al iniciar tienen prioridad el nivel explícito y la sesión; al cambiar de modelo se usa este valor. Un sufijo de razonamiento tiene prioridad.
pi-model-overrides-help = Cada valor de tokens se hereda por separado. Solo se guardan los campos modificados.
pi-trust-always-title = ¿Confiar en los proyectos por defecto?
pi-trust-always-body = Pi confiará en proyectos sin decisión aplicable, cargará su configuración y ejecutará sus extensiones. Las decisiones explícitas y extensiones de confianza tienen prioridad.
pi-telemetry-env-on = PI_TELEMETRY controla esta preferencia: activado
pi-telemetry-env-off = PI_TELEMETRY controla esta preferencia: desactivado
pi-codemode-help = Los ajustes de codemode requieren la extensión codemode integrada y su herramienta activadas.
pi-thinking-budget-help = Solo se aplica a proveedores y modelos que admiten presupuestos de tokens.
pi-cache-warming-help = Las solicitudes de precalentamiento generan consumo.
pi-telemetry-help = Controla la telemetría de instalación, no las actualizaciones ni todos los análisis.
pi-provider-retry-help = Pi recomienda mantener 0.
pi-trust-always-confirm = Confiar por defecto
pi-choice-ask = Preguntar
pi-choice-always = Confiar siempre
pi-choice-never = No confiar nunca
pi-choice-codemode-on = Herramientas directas y Codemode
pi-choice-codemode-only = Solo Codemode
pi-choice-streaming = Durante la transmisión
pi-choice-idle = También en reposo
pi-choice-auto = Automático

pi-thinking-budgets = Presupuestos de razonamiento (tokens)
pi-model-unavailable-short = No disponible
pi-models-unavailable = No se pudo cargar la lista de modelos
pi-map-model = Modelo
pi-map-reserve = Tokens reservados
pi-map-keep = Tokens recientes
pi-map-token-action = { $field }: { $action }
pi-tools-add = Añadir
pi-tools-custom = Personalizado…
pi-tool-remove = Quitar { $tool }
pi-tools-preview = Al iniciar: { $tools }
pi-npm-invalid = Introduce un comando con comillas cerradas y un primer argumento no vacío.
pi-timeout-off = Desactivado
pi-npm-help = Las comillas del shell conservan espacios y argumentos vacíos.
pi-budget-input = Presupuesto de razonamiento { $level } (tokens)

pi-group-resource-paths = Rutas de recursos
pi-field-resource-extensions = Extensiones
pi-field-resource-skills = Habilidades
pi-field-resource-prompts = Prompts
pi-field-resource-themes = Temas
pi-resource-paths-help = Entradas originales del archivo de este ámbito, en orden.
pi-resource-unsupported = Formato no compatible · solo lectura
pi-resource-absent = Clave ausente
pi-resource-empty = Matriz vacía []
pi-resource-up = Subir
pi-resource-down = Bajar
pi-resource-remove = Eliminar entrada
pi-resource-add = Añadir
pi-resource-clear = Vaciar matriz []
pi-resource-remove-key = Eliminar clave
pi-resource-entry-actions = Acciones de la entrada

# Pi configuration files
pi-files-models = Modelos y proveedores
pi-files-mcp = MCP
pi-files-startup-only = Pi lee este archivo al iniciar una sesión nueva. Las sesiones existentes no se recargan.
pi-files-global-only = Este archivo es solo global. Selecciona el ámbito global para editarlo.
pi-files-comments = Al guardar se eliminan los comentarios del archivo.
pi-files-add = Añadir…
pi-files-edit = Editar…
pi-files-delete = Eliminar
pi-files-override = Sobrescritura
pi-files-definition = Definición completa
pi-files-disabled = Desactivado
pi-files-duplicate = El nombre entra en conflicto con una entrada existente.
pi-files-invalid = No se pudo leer o guardar la entrada. Revisa los campos y el archivo de configuración.
pi-files-secret-set = Establecido · mantener
pi-files-secret-keep = Mantener
pi-files-secret-replace = Reemplazar con un valor nuevo
pi-files-secret-remove = Quitar
pi-files-name = Nombre
pi-files-key = Clave
pi-files-model = Modelo
pi-files-add-model = Añadir modelo
pi-files-on = Activado
pi-files-off = Desactivado

# Structured configuration editor
pi-files-label-name = Nombre visible
pi-files-label-id = ID del modelo
pi-files-label-baseUrl = URL base
pi-files-label-api = API
pi-files-label-apiKey = Clave de API
pi-files-label-authHeader = Cabecera de autorización
pi-files-label-oauth = OAuth
pi-files-label-compat = Compatibilidad
pi-files-label-models = Modelos
pi-files-label-modelOverrides = Sobrescrituras de modelos
pi-files-label-enabled = Activado
pi-files-label-exposure = Exposición
pi-files-label-type = Transporte
pi-files-label-description = Descripción
pi-files-label-command = Comando
pi-files-label-url = URL
pi-files-label-cwd = Directorio de trabajo
pi-files-label-timeout = Tiempo de espera
pi-files-label-toolExposure = Exposición de herramientas
pi-files-label-args = Argumentos
pi-files-label-env = Variables de entorno
pi-files-label-headers = Cabeceras
pi-files-label-clientId = ID del cliente
pi-files-label-clientSecret = Secreto del cliente
pi-files-label-callbackPort = Puerto de retorno
pi-files-label-callbackUrl = URL de retorno
pi-files-label-scope = Permisos
pi-files-label-clientName = Nombre del cliente
pi-files-label-clientRegistration = Registro del cliente
pi-files-label-authServerMetadataUrl = URL de metadatos de autorización
pi-files-label-provider = Proveedor
pi-files-label-reasoning = Razonamiento
pi-files-label-contextWindow = Ventana de contexto
pi-files-label-maxTokens = Tokens máximos de salida
pi-files-label-input = Tipos de entrada
pi-files-label-cost = Coste
pi-files-label-thinkingLevelMap = Mapa de niveles de razonamiento
pi-files-label-inputLimits = Límites de entrada
pi-files-label-promptCache = Caché de prompts
pi-files-label-samplingParams = Parámetros de muestreo
pi-files-label-samplingParamsByThinkingLevel = Muestreo por nivel de razonamiento
pi-files-label-autoEnableCodemode = Activar Codemode automáticamente
pi-files-providers = Proveedores
pi-files-servers = Servidores MCP
pi-files-automation = Codemode
pi-files-empty = Sin entradas
pi-files-basic = Información básica
pi-files-connection = Conexión
pi-files-exposure-section = Exposición
pi-files-authentication = Autenticación
pi-files-advanced = Avanzado
pi-files-back = Volver
pi-files-stage = Preparar cambios
pi-files-secret-present = Establecido
pi-files-add-value = Valor nuevo
pi-files-confirm-add = Añadir
pi-files-definition-kind = Definición
pi-files-provider-summary =
    { $models ->
        [one] { $models } modelo
       *[other] { $models } modelos
    } · { $overrides ->
        [one] { $overrides } sobrescritura
       *[other] { $overrides } sobrescrituras
    }

# Pi provider authentication
pi-auth-title = Autenticación
pi-auth-help = Las credenciales se guardan en auth.json de Pi. Los cambios se aplican por completo en sesiones nuevas. Gupi no reconecta ni sincroniza las listas de modelos de las sesiones existentes.
pi-auth-add = Añadir clave API…
pi-auth-replace = Reemplazar clave API…
pi-auth-api-key = Clave API
pi-auth-oauth = OAuth
pi-auth-unknown = Desconocido
pi-auth-missing = Sin credenciales guardadas
pi-auth-set = Ya configurada
pi-auth-empty = No hay proveedores guardados. Añade una clave API para empezar.
pi-auth-provider = ID del proveedor
pi-auth-key-placeholder = Introduce una clave API nueva
pi-auth-saving = Guardando…
pi-auth-candidates = Elegir proveedor
pi-auth-check = Comprobar configuración
pi-auth-checking = Comprobando configuración
pi-auth-ready = Pi encontró una configuración de credenciales utilizable. Esto no valida el token.
pi-auth-not-ready = Pi no encontró una configuración de credenciales utilizable.
pi-auth-invalid = Pi indicó una configuración no válida.
pi-auth-check-failed = No se pudo comprobar la configuración.
pi-auth-provider-not-found = Proveedor no encontrado.
pi-auth-not-configured = Credenciales sin configurar.
pi-auth-not-available = Credenciales no disponibles.
pi-auth-invalid-state = Pi no pudo leer el estado de autenticación.
pi-auth-copy-login = Copiar comando de inicio de sesión
pi-auth-login-help = Comando copiado. Ejecútalo en la terminal de Pi para volver a iniciar sesión.
pi-auth-oauth-help = Solo se muestra el registro local. Pi puede intentar renovar las credenciales al usarlas. Vuelve a iniciar sesión si es necesario.
pi-auth-expired = La fecha de vencimiento registrada ya pasó
pi-auth-expires = Vencimiento registrado: { $time }
pi-auth-remove = Eliminar credenciales…
pi-auth-logout = Cerrar sesión…
pi-auth-remove-title = ¿Eliminar las credenciales de «{ $provider }»?
pi-auth-logout-title = ¿Cerrar la sesión de «{ $provider }»?
pi-auth-remove-help = Solo se eliminan las credenciales locales. Los tokens del servidor no se revocan. Las variables de entorno o apiKey en models.json pueden seguir autenticando.
pi-auth-remove-env = También se eliminarán los valores de entorno y configuración del proveedor.
pi-auth-remove-confirm = Eliminar
pi-auth-logout-confirm = Cerrar sesión
pi-auth-replace-title = ¿Reemplazar las credenciales de «{ $provider }»?
pi-auth-replace-help = Se reemplazará toda la credencial guardada, incluidos tokens y campos desconocidos, por una clave API.
pi-auth-replace-confirm = Reemplazar
pi-auth-read-error = No se pudo leer auth.json.
pi-auth-parse-error = auth.json debe contener un objeto JSON válido. La edición está desactivada.
pi-auth-busy = auth.json está ocupado. Inténtalo de nuevo.
pi-auth-conflict = Este proveedor cambió en el disco. Recarga e inténtalo de nuevo.
pi-auth-write-error = No se pudo escribir auth.json. Recarga para comprobar el estado actual.
pi-auth-input-error = Elige un proveedor o introduce un ID no vacío de una sola línea y una clave API.
pi-auth-login-select-help = Comando copiado. Ejecuta /login en la terminal de Pi y elige el proveedor.

# Authentication and model provider settings
pi-files-auth-stored = Credenciales guardadas en Autenticación
pi-files-manage-auth = Gestionar en Autenticación
pi-files-api-key-auth-help = Si hay credenciales guardadas en Autenticación, Pi no recurre a este apiKey. Las credenciales guardadas no garantizan una autenticación válida.
pi-auth-models-help = Las credenciales guardadas afectan al uso de apiKey en models.json. Pi gestiona la autenticación según las reglas del proveedor.
pi-auth-edit-models = Editar en Modelos y proveedores

pi-provider-empty-id = ⟨ID vacío⟩
pi-auth-check-unavailable = Pi no puede comprobar este ID de proveedor.

settings-skill-name-help = Nombre de carpeta. Pi recomienda minúsculas, dígitos y guiones simples, con un máximo de 64 caracteres.

settings-skill-name-warning = Este nombre no sigue las recomendaciones de Pi; se puede crear. Aquí no se valida el campo name de SKILL.md.

settings-prompt-name-help = Se invoca con /nombre. No se permiten espacios en blanco.

settings-prompt-invalid-name = Usa un nombre de archivo válido sin espacios ni separadores de ruta.

shortcut-add-title = Añadir tarea de plantilla

shortcut-edit-title = Editar tarea de plantilla

shortcut-options-failed = No se pudieron cargar las plantillas o las opciones de modelo. Comprueba la conexión con Pi y reintenta.

pi-auth-row-action = { $provider }: { $action }

pi-auth-add-title = Añadir clave API

pi-auth-replace-editor-title = Reemplazar clave API

temporary-clean-title = ¿Limpiar los directorios de trabajo liberados?

settings-package-remove-title = ¿Quitar «{ $name }»?

settings-resource-delete-title = ¿Mover «{ $name }» a la papelera?

shortcut-delete-title = ¿Eliminar la tarea de plantilla «{ $name }»?

settings-key-control-label = { $command }: { $binding }
settings-key-control-recording = { $command }: { $binding } — { $state }

# MCP CLI login and last-check results
pi-mcp-help = Estas acciones usan el MCP integrado de Pi. Las extensiones pueden tener otros estados de sesión. Los servicios con auth.provider pueden requerir inicio de sesión aquí y funcionar en las sesiones.
pi-mcp-reconnect = Para cargar toda la configuración MCP guardada en una sesión activa, elija Volver a conectar en el menú de conversación. Las sesiones nuevas la cargan automáticamente.
pi-mcp-global-cwd = La comprobación global usa una carpeta temporal vacía; las rutas relativas pueden comportarse de otro modo en las sesiones.
pi-mcp-save-first = Guarde o descarte los cambios primero
pi-mcp-check = Comprobar conexión
pi-mcp-running = En curso…
pi-mcp-last-check = Última comprobación { $time }
pi-mcp-config-error = La configuración contiene errores
pi-mcp-untrusted = Proyecto no confiable; Pi solo usa la configuración global
pi-mcp-resources = Recursos disponibles
pi-mcp-connected = { $count ->
    [one] Conectado ({ $count } herramienta)
   *[other] Conectado ({ $count } herramientas)
    }
pi-mcp-needs-auth = Inicio de sesión necesario
pi-mcp-connection-failed = Error de conexión
pi-mcp-disconnected = Sin conexión
pi-mcp-not-checked = Sin comprobar
pi-mcp-unsupported-name = Pi no admite iniciar o cerrar sesión con este nombre mediante la CLI
pi-mcp-login = Iniciar sesión
pi-mcp-logout = Cerrar sesión
pi-mcp-login-title = Iniciar sesión en el servidor MCP «{ $name }»
pi-mcp-logout-title = ¿Cerrar sesión en el servidor MCP «{ $name }»?
pi-mcp-login-help = Si es necesario, Pi abre un navegador. Complete allí el inicio de sesión.
pi-mcp-logout-help = Elimina las credenciales locales sin revocar la autorización del servidor ni desconectar inmediatamente las sesiones activas. Vuelva a conectarlas para actualizar la conexión.
pi-mcp-login-terminal = Si no aparece un navegador, cancele y ejecute pi mcp login -- { $name } en un terminal.
pi-mcp-completed = Comando completado
pi-mcp-cancelled = Cancelado
pi-mcp-timeout = Tiempo agotado; resultados incompletos
pi-mcp-login-failed = Error al iniciar sesión. Las credenciales pueden haberse guardado antes del error de conexión. Compruebe la conexión.
pi-mcp-failed = Error en la operación
pi-mcp-close = Cerrar
pi-mcp-scope-project = Proyecto
pi-mcp-disabled = Deshabilitado
pi-mcp-check-failed = Error en la comprobación
pi-mcp-check-timeout = Tiempo de comprobación agotado; resultados incompletos

workspace-changes = Cambios
workspace-show-turn-files = Mostrar los archivos de este turno
workspace-hide-turn-files = Ocultar los archivos de este turno
workspace-latest-changes = Cambios del último turno
workspace-git-changes = Cambios de Git
workspace-close-tab = Cerrar pestaña
workspace-close-others = Cerrar las demás pestañas
workspace-close-right = Cerrar pestañas a la derecha
workspace-out-of-scope = Esta respuesta está fuera del ámbito actual.
workspace-net-zero = Todos los cambios de esta respuesta se han anulado entre sí.
workspace-open-file = Abrir en la pestaña Archivos
workspace-next-operations = Siguientes operaciones
workspace-open-change = Abrir { $path } en el espacio de trabajo

history-open = Abrir el historial de la conversación
history-peek = Ver el historial temporalmente
history-close = Cerrar el historial de la conversación
workspace-return = Volver al espacio de trabajo
history-panel-title = Historial
history-panel-options = Opciones del historial
workspace-view-changes = Ver cambios

workspace-new-tab = Nueva pestaña
workspace-all-tabs = Todas las pestañas
workspace-tools = Herramientas
workspace-recent = Recientes
workspace-no-changes = Esta conversación aún no tiene cambios.
workspace-recent-unavailable = Estos cambios no están disponibles en el ámbito actual.
workspace-just-now = Ahora mismo
workspace-minutes-ago = Hace { $count } min
workspace-maximize = Maximizar espacio de trabajo
workspace-restore = Restaurar espacio de trabajo

# Direct Shell command output
shell-title = Shell
shell-running = Comando en ejecución
shell-stopping = Deteniendo comando
shell-stop = Detener comando
shell-cancelled = Cancelado
shell-exit-code = Código de salida { $code }
shell-completed = Completado · estado de salida no disponible
shell-excluded = No se incluye en el contexto del modelo
shell-show-all = Mostrar toda la salida
shell-show-less = Mostrar menos salida
shell-open-full-output = Abrir salida completa
shell-display-truncated = Solo se muestra la salida más reciente.

titlebar-git-branch = Rama de Git: { $name }
titlebar-git-detached = HEAD separado: { $name }

# Diff reader
diff-worktree = Git
diff-unstaged = Sin preparar
diff-staged = Preparados
diff-untracked = Sin seguimiento
diff-filter = Filtrar rutas…
diff-previous-file = Archivo anterior
diff-next-file = Archivo siguiente
diff-unified = Unificado
diff-split = En paralelo
diff-wrap = Ajustar líneas
diff-actions = Acciones del archivo
diff-word = Diferencias por palabra
diff-context = Todas las líneas sin cambios
diff-expand-file = Expandir este archivo
diff-copy-path = Copiar ruta del archivo
diff-copy-patch = Copiar parche
diff-copy-content = Copiar texto completo del archivo
diff-external = Abrir en editor externo
diff-refresh = Actualizar los cambios de Git
diff-show-git-list = Mostrar la lista de cambios de Git
diff-hide-git-list = Ocultar la lista de cambios de Git
diff-refresh-failed = No se pudieron actualizar los cambios. Los resultados anteriores pueden estar desactualizados.
diff-loading = Cargando cambios…
diff-not-repository = Esta carpeta no está en un árbol de trabajo de Git
diff-empty = Sin cambios
diff-no-results = Ningún archivo coincide
diff-retry = Reintentar
diff-recorded-context = Cambios de esta ejecución · solo contexto registrado
diff-added = Añadido
diff-deleted = Eliminado
diff-modified = Modificado
diff-conflict = Conflicto · solo lectura
diff-special = Archivo especial · solo lectura
diff-binary = Archivo binario
diff-too-large = Este archivo supera los límites del lector de texto
diff-git-unavailable = Git no está disponible. Instala Git y actualiza.
diff-files = Archivos
diff-conflicts = Conflictos
diff-direction-staged = HEAD → índice
diff-direction-unstaged = Índice → árbol de trabajo
diff-direction-untracked = Vacío → árbol de trabajo
diff-updating = Actualizando la versión anterior…
diff-collapse-file = Contraer este archivo
diff-update-failed = No se pudo actualizar esta versión
diff-reading-options = Opciones de lectura
diff-reading-options-narrow = Opciones de lectura: el área es demasiado estrecha para la vista en paralelo; al ampliarla se restaura la vista preferida
diff-view = Vista
diff-display = Visualización
diff-list-view = Lista
diff-tree-view = Árbol
diff-stats-incomplete = Estadísticas incompletas

workspace-back-conversation = Volver a la conversación
workspace-back-content = Volver al contenido
workspace-open = Abrir espacio de trabajo
workspace-close = Cerrar espacio de trabajo

diff-invalid-path = El nombre del archivo no es UTF-8 válido y no se puede leer
diff-no-text-changes = Sin cambios de texto

resource-open-failed = No se pudo abrir el archivo. Puede que ya no exista o que no haya una aplicación disponible.
link-not-opened = Este tipo de enlace no se puede abrir aquí.
resource-shown-runnable = Gupi mostró { $name } en su carpeta porque el archivo puede ejecutar programas.

diff-conflict-label = Conflicto
diff-read-failed = No se pudieron leer los cambios. Vuelve a intentarlo.

# Conversation navigation
conversation-navigation-jump = Ir al mensaje del usuario { $number }: { $question }
conversation-navigation-current = Intervalo actual. Ir al mensaje del usuario { $number }: { $question }
conversation-navigation-no-text = Sin contenido de texto

error-technical-details = Detalles técnicos
conversation-load-failed = No se pudo cargar el contenido de la conversación.
conversation-refresh-failed = No se pudo actualizar el contenido de la conversación. El contenido mostrado puede estar desactualizado.
history-load-failed = No se pudo cargar el historial de la conversación.
history-refresh-failed = No se pudo actualizar el historial de la conversación. El historial mostrado puede estar desactualizado.
conversation-runtime-failed = Se produjo un problema al ejecutar Pi.
conversation-storage-failed = No se pudo acceder a los datos locales de las conversaciones. Consulte los detalles y compruebe la ubicación y los permisos de los archivos.
conversation-workspace-unsaved = No se pueden guardar los borradores sin enviar
conversation-workspace-corrupt = conversations.toml está dañado. Después de hacer una copia de seguridad, Gupi guardará los borradores en un archivo nuevo.
conversation-workspace-inaccessible = Gupi no pudo leer ni hacer una copia de conversations.toml. Comprueba los permisos del archivo y de su carpeta.
conversation-workspace-recover = Hacer una copia y restablecer
conversation-workspace-backup-title = Copia de seguridad de conversations.toml creada
conversation-workspace-backup-message = El archivo original se guardó como { $filename }.
composer-model-load-failed = No se pudieron cargar los modelos.
composer-thinking-load-failed = No se pudieron cargar las opciones de razonamiento.
composer-model-change-failed = No se pudo confirmar el cambio de modelo o nivel de razonamiento.
command-load-failed = No se pudieron cargar los comandos.
resource-files-failed = No se pudieron buscar archivos. Compruebe la ruta y vuelva a buscar.

quote-in-composer = Citar en el cuadro de mensaje
quote-select-text = Selecciona el texto que quieras citar.
quote-select-diff-lines = Selecciona números de línea de un solo lado de la diferencia.
quote-composer-unavailable = El borrador del mensaje normal no se puede editar ahora.
quote-message-title =
    { $role ->
        [user] Usuario — Contenido al seleccionar:
       *[assistant] Asistente — Contenido al seleccionar:
    }
quote-file-title = Archivo — Contenido al seleccionar: { $path }, líneas { $start }–{ $end }
quote-turn-title = Cambios del turno — Contenido al seleccionar: { $path }, { $side ->
        [original] lado original
       *[modified] lado modificado
    }, líneas { $start }–{ $end }
quote-staged-title = Git · Preparado — Contenido al seleccionar: { $path }, { $side ->
        [original] lado original
       *[modified] lado modificado
    }, líneas { $start }–{ $end }
quote-unstaged-title = Git · Sin preparar — Contenido al seleccionar: { $path }, { $side ->
        [original] lado original
       *[modified] lado modificado
    }, líneas { $start }–{ $end }
quote-untracked-title = Git · Sin seguimiento — Contenido al seleccionar: { $path }, { $side ->
        [original] lado original
       *[modified] lado modificado
    }, líneas { $start }–{ $end }
quote-disabled-menu =
    { $reason ->
        [selection] Citar en el cuadro de mensaje — selecciona texto
        [diff] Citar en el cuadro de mensaje — selecciona líneas de un lado
       *[composer] Citar en el cuadro de mensaje — borrador no editable
    }

quote-action = Citar
quote-line-count = { $lines } líneas
quote-more-lines = … { $lines } líneas más
quote-comment-placeholder = Añadir comentario (opcional)…
quote-comment-prefix = { "Comentario: " }
quote-message-short =
    { $role ->
        [user] Tu mensaje
       *[assistant] Respuesta del asistente
    }
quote-file-short = { $name } · líneas { $start }–{ $end }
quote-diff-short = { $name } · { $side ->
        [original] lado original
       *[modified] lado modificado
    } · { $start }–{ $end } líneas
quote-command-unavailable = Este comando aún no admite citas. Reescríbelo como un mensaje normal o elimina las citas antes de enviarlo.
quote-invalid-boundary = Antes de enviar, mueve la cita fuera del bloque de código, comentario u otro bloque de Markdown que la contiene.

quote-count =
    { $count ->
        [one] { $count } cita
       *[other] { $count } citas
    }
quote-selected-text = Texto seleccionado:
quote-list-source = { $source }:
quote-user-comment = Comentario del usuario:
quote-edit-comment = Editar comentario
quote-delete-number = Eliminar cita { $number }: { $source }
quote-clear = Borrar citas
quote-edit-label = Editar comentario { $number }: { $source }
files-unavailable = Vista previa no disponible
files-open-external = Abrir con la aplicación predeterminada
image-preview-fit = Ajustar
image-preview-actual-size = Tamaño real

shell-placeholder = Escribe un comando para ejecutar
shell-command = Comando de Shell
shell-include = Incluir en el contexto
shell-context-help = ! incluye la salida en el contexto del modelo; !! la excluye. Pulsa ! dos veces al entrar en Shell para excluirla. Los comandos no generan respuestas del modelo.
shell-return-help = Volver al mensaje; Esc detiene primero las tareas activas.
shell-return = Volver al mensaje
shell-run = Ejecutar
shell-input-running = Comando en ejecución; puedes detenerlo en la conversación
shell-history-previous = Comando anterior
shell-history-next = Comando siguiente

conversation-input-handled = Enviado a la extensión

tool-nested-calls = Llamadas anidadas
tool-nested-show-all = Mostrar todas las llamadas registradas
tool-nested-recent = Mostrar solo las últimas 8
tool-nested-incomplete = El registro de Pi está incompleto: pueden faltar llamadas o argumentos, o quedar llamadas sin finalizar.
tool-nested-arguments-omitted = Pi omitió estos argumentos.
tool-nested-duration = { $milliseconds } ms
tool-trace-duration = Duración de { $milliseconds } milisegundos

pi-settings-newer-edits = Los ajustes se guardaron, pero hay cambios más recientes. Descarta los nuevos cambios de la página guardada antes de volver a guardar.
pi-settings-refresh-conflict = El archivo cambió externamente. Se conservaron tus cambios locales. Guárdalos para usarlos o descártalos.
pi-map-refresh-draft = Se conservaron el mapa local y la entrada no válida. Corrige o descarta la entrada y vuelve a cargar para combinar las otras claves.
pi-settings-refresh-rejected = No se pudo aplicar la actualización. Se conservaron tus cambios.

settings-search = Buscar ajustes
settings-search-empty = No hay ajustes coincidentes
settings-search-empty-description = No hay ajustes en { $domain } que coincidan con «{ $query }».
settings-clear-search = Borrar búsqueda

# Owned settings pages
settings-connection-description = Comprobar y guardar el ejecutable Pi que usa Gupi.
settings-key-table-command = Comando y descripción
settings-key-table-binding = Atajo y acciones
settings-pi-current = Conexión actual
settings-pi-saved-connection = Pi guardado
pi-list-item-action = { $action }: { $field }, elemento { $index }

pi-files-open-file = Abrir { $filename }
settings-key-app-heading = Atajos dentro de Gupi
settings-key-app-help = Úsalos en Gupi; cada comando indica dónde se aplica.
settings-key-launcher-help = Mostrar la ventana temporal, incluso con Gupi en segundo plano.
settings-theme-preview = Gupi · Vista previa del tema

# Conversation tool previews and records
tool-detail-view-record = Ver el registro completo…
tool-detail-copy-command = Copiar comando
tool-detail-copy-output = Copiar salida
tool-detail-copy-section = Copiar todo el texto registrado de esta sección
tool-preview-first-lines = Se muestra el inicio ({ $shown } de { $total } líneas).
tool-preview-last-lines = Se muestra el final ({ $shown } de { $total } líneas).
tool-preview-first-fragment = Solo se muestra un fragmento del inicio.
tool-preview-last-fragment = Solo se muestra un fragmento del final.
tool-preview-images = Imágenes registradas: { $count }
tool-preview-patch = Parche registrado
tool-preview-nested = Llamadas anidadas registradas: { $count }
tool-preview-nested-failed = Llamadas anidadas fallidas: { $count }
shell-no-output = Sin salida
tool-preview-failed-steps = Pasos fallidos: { $count }
