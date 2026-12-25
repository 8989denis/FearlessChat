locale-name = Español
settings = Ajustes

profile = Perfil
    .avatar = Foto de perfil
    .avatar-change = Cambiar la foto
    .avatar-remove = Quitar la foto
    .status-online = Activo ahora

chat-last-seen = { $minutes ->
    [0] Activo hace un momento
    [1] Activo hace un minuto
   *[other] Activo hace { $minutes } minutos
}

copy = Copiar
copied = Copiado

account = Cuenta
appearance = Apariencia

# --- navegación ---
nav-chats = Chats
nav-contacts = Contactos
nav-discover = Descubrir
nav-communities = Comunidades
nav-me = Yo

# --- común ---
common-cancel = Cancelar
common-save = Guardar
common-back = Volver

# --- primer inicio ---
onboarding-badge = Privado. Sin servidor. Gratis.
onboarding-title = Tu identidad es tuya
onboarding-sub = FearlessChat es un mensajero local: los datos se quedan en este dispositivo y los mensajes viajan por la mixnet de Nym. Crea tu primera identidad.
onboarding-name = ¿Cómo te llamamos?
onboarding-name-ph = p. ej. Alex
onboarding-create = Crear identidad
onboarding-note = Sin correo, teléfono ni contraseña. Puedes tener varias identidades y cambiar entre ellas.

# --- chats ---
chats-title = Chats
chats-empty-title = Silencio…
chats-empty-body = Aún no tienes conversaciones. Añade un contacto con su dirección Nym — la tuya está en Contactos.
chats-add = Añadir contacto
chats-you-prefix = Tú:

# --- conversación ---
chat-private = Chat privado por la mixnet
chat-preview-mode = Vista previa sin mixnet
chat-placeholder = Escribe un mensaje…
chat-send = Enviar
chat-empty = El comienzo de vuestra conversación. Di algo bonito.
chat-delivery-pending = enviando…
chat-delivery-sent = entregado a la mixnet
chat-delivery-failed = error al enviar
chat-delivery-local = solo local (vista previa)

# --- contactos ---
contacts-title = Contactos
contacts-your-address = Tu dirección Nym
contacts-your-address-hint = Comparte esta dirección o el código QR con quien quieras hablar. La dirección pertenece a este dispositivo, no a una cuenta en la nube.
contacts-address-loading = La dirección aparecerá cuando la mixnet esté conectada.
contacts-copy-address = Copiar dirección
contacts-list-title = Tus contactos
contacts-empty = Sin contactos en esta identidad. Añade a alguien por su dirección Nym o deja que escanee tu QR.
contacts-add = Añadir contacto
contacts-delete = Eliminar contacto
contacts-note = Nota

contact-add-title = Nuevo contacto
contact-name = Nombre
contact-name-ph = p. ej. Ola
contact-address = Dirección Nym o invitación
contact-address-ph = souls://chat/… o la dirección sola
contact-address-hint = Puedes pegar la invitación entera — la app extrae la dirección.
contact-note-ph = Nota (opcional)
contact-err-invalid = Eso no parece una dirección Nym válida.
contact-err-duplicate = Ese contacto ya existe en esta identidad.

# --- descubrir / Iskra ---
discover-title = Descubrir
discover-badge = Módulo de citas • vista previa
discover-demo-title = Citas sin servidor central
discover-demo-body = Abajo hay una vista previa funcional del mazo con perfiles de demo. En la versión completa los perfiles de citas son una capa opcional sobre la identidad, y los matchs y el chat van por la mixnet.
discover-like = Me gusta
discover-pass = Pasar
discover-liked-note = Me gusta guardado (demo). Los matchs y el chat llegarán con el módulo.
discover-end-title = Eso es todo por ahora
discover-end-body = Era una vista previa del mazo. En el módulo real los perfiles vienen de gente que compartió su ficha a propósito.
discover-again = Empezar de nuevo
discover-progress = Perfil { $current } de { $total }

# --- comunidades ---
communities-title = Comunidades
communities-status = En diseño
communities-lead = La parte pública de FearlessChat sobre protocolos abiertos — sin servidor que mantener.
communities-nostr-title = Perfil portátil (Nostr)
communities-nostr-body = Tu identidad es un par de claves. Perfil, seguidores y publicaciones te los llevas a cualquier app de Nostr — también desde aquí, sin pedir permiso.
communities-groups-title = Grupos y canales
communities-groups-body = Comunidades moderadas localmente por sus miembros, con cifrado de extremo a extremo en charlas privadas. Sin censor global ni punto único de fallo.
communities-media-title = Medios
communities-media-body = Fotos y archivos no caben en la mixnet. Se cifrarán en el dispositivo y se guardarán fuera — por la mixnet solo pasará el puntero y la clave.
communities-note = Alcance y orden del trabajo: docs/ARCHITECTURE.md.

# --- cartera ---
wallet-title = Cartera
wallet-status = En diseño
wallet-lead = Pagos P2P sin intermediario — previstos como Lightning no custodial (Nostr Wallet Connect / LNURL). La app nunca guarda tu dinero.
wallet-lightning-title = Pagos y propinas
wallet-lightning-body = Pagar y cobrar con tu propia cartera Lightning. Sin saldo en FearlessChat, sin fondos bloqueados.
wallet-legal-title = Antes de que esto vaya en serio
wallet-legal-body = Intermediar pagos trae obligaciones regulatorias (KYC/AML), impuestos y reglas de las tiendas. Primero la decisión legal, después el código — sin saldos falsos.
wallet-note = Detalles y decisiones abiertas: docs/ARCHITECTURE.md, sección «Pagos».
wallet-row = Cartera
wallet-row-sub = Pagos P2P — pronto

# --- yo / perfil ---
me-title = Yo
me-identity = Tu identidad
me-identities = Identidades
me-add-identity = Añadir identidad
me-edit = Editar perfil
me-name = Nombre
me-bio = Sobre mí
me-bio-ph = Unas palabras sobre ti (opcional)
me-save = Guardar perfil
me-saved = Guardado
me-verified = Verificada
me-not-verified = No verificada
me-verification-title = Verificación de identidad
me-verification-status = En preparación
me-verification-body = La insignia «verified» solo aparecerá tras comprobar tu documento un emisor de confianza (p. ej. mObywatel / eIDAS) y estará firmada criptográficamente. Un campo de perfil no prueba nada, así que no mostramos ninguno.
me-network = Conexión
me-address-none = La dirección Nym aún no está lista.
me-local-title = Tus datos se quedan aquí
me-local-body = Identidades, contactos e historial se guardan solo en este dispositivo. No hay servidor de FearlessChat, ni cuenta en la nube, ni copia fuera de tu control.
me-about = FearlessChat 0.2.0 • Rust + Dioxus + mixnet Nym

# --- añadir identidad ---
identity-add-title = Nueva identidad
identity-name-ph = p. ej. Alex — privado
identity-create = Crear identidad

qr-error = No se pudo generar el código QR.

# --- estado de red ---
net-starting = Iniciando…
net-connecting = Conectando…
net-ready = Conectado
net-error = Desconectado
net-preview = Vista previa

# --- días ---
day-today = Hoy
day-yesterday = Ayer

# --- modal / chat ---
modal-close = Cerrar
chat-not-found = Conversación no encontrada
contacts-delete-confirm = ¿Eliminar el contacto «{ $name }» con su historial? Esto no se puede deshacer.

# --- E2EE / MLS ---
e2ee-ready = Cifrado de extremo a extremo (MLS)
e2ee-waiting = Esperando al otro lado — los mensajes esperarán.
e2ee-retry = Reintentar

# --- hub de servicios / descubrir ---
discover-hub-lead = Activa los servicios que quieras tener a mano. La barra inferior cambia con ellos.
service-dating = Citas
service-dating-desc = Mazo de perfiles, me gusta y matchs. Capa opcional sobre tu identidad.
service-social = Comunidades
service-social-desc = Perfiles públicos, publicaciones y grupos en protocolos abiertos (Nostr / MLS).
service-auctions = Subastas
service-inpost = InPost
service-auctions-desc = Comprar y vender sin intermediario. Módulo en preparación.
service-inpost-desc = Paquetes y taquillas. Servicio externo previsto.
service-ready = Disponible
service-soon = Pronto
service-open = Abrir
service-enable = Activar
service-back = Volver a servicios
service-planned-title = En preparación
service-planned-body = Este módulo aún no tiene función. En vez de una maqueta mostramos el plan en docs/ARCHITECTURE.md.
service-about-title = Sobre el módulo
service-about-body = Alcance y orden del trabajo: docs/ARCHITECTURE.md en el repositorio.

svc-dating-deck = Mazo
svc-dating-liked = Me gusta
svc-about = Info
svc-social-feed = Canales
svc-auctions-screen = Subastas
svc-inpost-screen = Paquetes
discover-liked-empty = Aún no te ha gustado nada.

# --- yo / ajustes ---
me-settings-sub = Identidades, tema, idioma y privacidad.
me-identities-hint = Toca una identidad para editarla. Mantén pulsado para cambiarla.
me-theme = Tema
me-language = Idioma
me-language-hint = Las traducciones que faltan se completan con inglés.
identity-edit-title = Editar identidad

theme-deep-dark = Deep Dark
theme-midnight = Midnight
theme-ocean = Ocean
theme-forest = Forest
theme-sunset = Sunset
theme-light = Light

# --- chat: extensiones ---
chat-self-sub = Notas solo en este dispositivo
chat-self-banner = Es una conversación contigo mismo — nada sale de este dispositivo.
chat-emoji = Emoji
chat-attach = Adjuntar archivo
chat-file-too-big = Archivo demasiado grande (límite de 32 KB por la mixnet).
chat-file-open = Abrir

service-disable = Desactivar

chat-wallpaper = Fondo del chat
wall-default = Predeterminado
wall-aurora = Aurora
wall-dusk = Crepúsculo
wall-mint = Menta
wall-rose = Rosa
wall-amber = Ámbar

me-stats = Conversaciones en este dispositivo
me-stats-hint = El tamaño incluye el contenido de mensajes y los adjuntos de la base local.
me-stats-line = { $count ->
    [one] { $count } mensaje • { $size }
   *[other] { $count } mensajes • { $size }
}

# --- uzupełnienie tłumaczeń ---
settings-account = Cuenta
settings-appearance = Apariencia
settings-language = Idioma
settings-privacy = Privacidad y seguridad
settings-accessibility = Accesibilidad
settings-data = Datos
me-accent = Color de acento
me-accent-hint = Recolorea botones, insignias y degradados en todos los temas.
me-accent-default = Predeterminado del tema
me-reset = Restablecer
chats-filter-all = Todos
chats-filter-unread = No leídos
chats-filter-people = Personas
chats-filter-empty = Nada coincide con el filtro.
chats-section-notes = Notas
chats-section-people = Personas
chats-self-tag = Tú
wall-custom = Color personalizado
discover-block = Bloquear
discover-swipe-hint = Arrastra la tarjeta a izquierda o derecha.
people-meet-title = Conocer gente
people-meet-body = Los chats aleatorios (tipo Omegle) necesitan un punto de encuentro donde dos personas conectadas se encuentren. Plan: una sala en un relay abierto + señalización por la mixnet, con audio/vídeo directamente P2P (WebRTC).
people-block-title = Bloqueos
people-block-body = Una persona bloqueada no vuelve a aparecer ni en el mazo ni en los chats. El bloqueo funciona por identidad y, en el futuro, por un documento verificado.
people-block-tag = bloqueo • identidad
people-note = Plan completo: docs/ARCHITECTURE.md.
settings-all = Todos
settings-all-hint = Todos los ajustes en un solo lugar. Elige una pestaña arriba para acotar.
me-surname = Apellidos
me-identity-delete = Eliminar identidad
me-identity-delete-confirm = ¿Eliminar la identidad «{ $name }»? Se borrarán sus contactos, claves y todo el historial de mensajes. Esto no se puede deshacer.
me-sensitive = Datos sensibles
me-sensitive-local = solo local
me-sensitive-hint = Se guardan solo en la base de datos de este dispositivo (nunca se envían a la red). No introduzcas un CVV ni un PIN.
me-sensitive-empty = Aún no hay nada guardado.
me-sensitive-label = Etiqueta (p. ej. DNI)
me-sensitive-value = Valor
me-sensitive-add = Guardar en local
me-controls = Controles
privacy-block-gifs = Bloquear GIF de desconocidos
privacy-block-gifs-hint = Los GIF de personas que no están en tus contactos se muestran como un enlace simple (protección contra ataques con medios).
privacy-reduce-motion = Reducir movimiento
privacy-reduce-motion-hint = Desactiva animaciones y transiciones — ahorra batería en dispositivos lentos.
privacy-compact = Diseño compacto
privacy-compact-hint = Espaciado más ajustado, más contenido en pantalla.
me-security = Seguridad
me-security-e2ee = Cifrado de mensajes
me-security-mls = las claves se quedan en tus dispositivos
me-security-ciphersuite = Suite de cifrado
me-security-transport = Transporte
me-security-groups = Chats cifrados listos
me-security-local = Base de datos local
me-security-local-value = archivo binario en el dispositivo, sin cifrar en reposo
me-security-note = El estado se calcula con los datos actuales. El cifrado de extremo a extremo protege el contenido en tránsito; cifrar el archivo de la base con contraseña es el siguiente paso.
story-yours = Tu historia
story-new-title = Nueva historia
story-body = Contenido
story-body-ph = ¿Qué quieres mostrar un rato?
story-ttl = Visible durante
story-ttl-15m = 15 min
story-ttl-1h = 1 hora
story-ttl-6h = 6 horas
story-ttl-24h = 24 horas
story-ttl-48h = 48 horas
story-ttl-7d = 7 días
story-publish = Publicar
story-expired = caducada
story-expires-in = Caduca en { $time }
common-delete = Eliminar
common-close = Cerrar
chats-section-groups = Grupos
chats-groups-hint = Cada chat con MLS establecido es un grupo criptográfico. Grupos de varias personas: previsto.
chat-wall-too-big = El archivo de fondo es demasiado grande (límite de 2 MB).
chat-media-expand = Ampliar
wall-media = Fondo desde archivo
wall-pick-image = Imagen
wall-pick-video = Vídeo
wall-clear = Quitar fondo
call-audio = Llamada de audio
call-video = Videollamada
call-preview-ok = La cámara y el micrófono funcionan.
call-preview-err = No se pudo iniciar la cámara/micrófono: { $error }
call-preview-wait = Iniciando vista previa...
call-note = Es una vista previa local. Una llamada P2P con la otra persona necesita señalización WebRTC y está en preparación.
wallet-add-card = Añadir tarjeta
wallet-card-default = Mi tarjeta
wallet-cards-empty = Aún no hay tarjetas guardadas.
wallet-card-label = Etiqueta
wallet-card-number = Número de tarjeta
wallet-card-expiry = Válida hasta (MM/AA)
wallet-card-save = Guardar tarjeta
service-blog = Blog
service-blog-desc = Publicaciones sobre privacidad, funciones y hacia dónde va la app.
service-news = Noticias
service-news-desc = Novedades breves del proyecto, la red y la seguridad.
svc-blog-posts = Publicaciones
svc-news-feed = Noticias
service-demo-note = Contenido de demo — muestra el diseño. Un feed real llegará con la red.
blog-read-more = Leer más
chats-filter-groups = Grupos
chats-section-channels = Canales
groups-new = Nuevo grupo
groups-create = Crear grupo
groups-name = Nombre
groups-members = Miembros
groups-no-contacts = Añade un contacto primero: un grupo necesita miembros.
channels-new = Nuevo canal
channels-create = Crear canal
channels-subscribers = Suscriptores
channel-readonly = Solo el propietario puede publicar
channel-readonly-note = Estás suscrito a este canal: puedes leer, no publicar.
chat-channel-sub = Canal · solo lectura
chat-channel-owner-sub = Canal · tú publicas
chat-group-sub = Grupo · { $count } miembros
e2ee-group = Cifrado por separado para cada miembro (MLS)
svc-dating-people = Personas
me-font-size = Tamaño de letra
me-font-size-hint = Escala toda la interfaz — práctico en pantallas pequeñas.

chats-group-tag = Grupo
chats-channel-tag = Canal

# --- hasło bazy ---
lock-title = Base de datos bloqueada
lock-sub = Introduce tu contraseña para desbloquear los chats.
lock-password = Contraseña
lock-unlock = Desbloquear
lock-wrong = Contraseña incorrecta. Inténtalo de nuevo.
db-security = Protección de la base de datos
db-security-hint = Toda la base (identidades, claves, chats) se cifra con ChaCha20-Poly1305 usando una clave derivada de tu contraseña. Sin ella, los datos no se pueden leer.
db-status-encrypted = Cifrada
db-status-plain = Sin contraseña
db-password = Nueva contraseña (mín. 8 caracteres)
db-password-confirm = Repite la contraseña
db-set = Establecer contraseña
db-change = Cambiar contraseña
db-remove = Quitar contraseña
db-lock-now = Bloquear ahora
db-saved = Contraseña establecida. Se pedirá tras reiniciar.
db-removed = Contraseña eliminada: la base se guarda sin cifrar.
db-mismatch = Las contraseñas no coinciden.
db-too-short = La contraseña debe tener al menos 8 caracteres.
db-failed = No se pudo guardar la contraseña.
db-warn = Aviso: olvidar la contraseña significa perder los datos: no hay copia de la clave.

# --- podgląd mediów i plików ---
common-collapse = Contraer
chat-text-expand = Ver texto completo
wall-pick-file = Elegir archivo
chat-zoom-in = Acercar
chat-zoom-out = Alejar
chat-zoom-reset = Restablecer zoom
chat-media-save = Guardar
file-from = { $name } · { $time }

# --- dodawanie członków ---
groups-add-member = Añadir persona
groups-add = Añadir

# --- eksport/import i czcionka ---
chats-filter-channels = Canales
me-font-smaller = Letra más pequeña
me-font-bigger = Letra más grande
transfer-title = Copia de chats
transfer-hint = Exporta los chats con multimedia a un solo archivo binario o impórtalos en otro dispositivo.
transfer-export = Exportar
transfer-export-all = Exportar todo
transfer-import = Importar
transfer-scope-all = Todos los chats
transfer-scope-chat = Este chat
transfer-password = Contraseña del archivo (opcional)
transfer-password-hint = Déjalo vacío para guardar sin contraseña.
transfer-download = Descargar archivo
transfer-import-title = Importar chats
transfer-file = Archivo de base de datos
transfer-decode = Leer archivo
transfer-pick-chats = Elige los chats a importar
transfer-import-selected = Importar seleccionados
transfer-done = Chats importados: { $count }
transfer-no-file = Primero elige un archivo.
transfer-bad-password = No se pudo leer el archivo (contraseña incorrecta o dañado).
transfer-export-done = Archivo listo para descargar.

# --- serwery społeczności ---
server-new = Nuevo servidor
server-create = Crear servidor
server-channels = Canales
server-channels-count = Canales: { $count }
server-new-channel = Nuevo canal
server-kind-text = Texto
server-kind-announce = Anuncios
server-empty = Aún no hay servidores. Crea el primero.
server-delete-confirm = ¿Eliminar el servidor «{ $name }»? Sus canales quedan como chats normales.
server-permissions-hint = Permisos: el dueño crea canales y elimina el servidor; en «Anuncios» solo publica el dueño, en canales «Texto» escriben todos los miembros.
server-open = Abrir
server-owner-tag = Dueño
server-no-channels = Aún no hay canales.
server-channel-kind = Tipo de canal
server-channel-readonly-hint = Aquí solo publica el dueño.
server-channel-text-hint = Escriben todos los miembros.

chat-delete-message = Eliminar mensaje
common-saved = Guardado

me-material = Material de superficie
me-material-hint = El aspecto de tarjetas, burbujas y barra de navegación.
material-default = Predeterminado
material-matte = Mate
material-glass = Cristal líquido
language-default = Predeterminado ({ $language })
material-frosted = Cristal esmerilado
material-noir = Cristal negro

thought-placeholder = ¿Qué está pasando?
thought-send = Compartir

qr-save = Guardar código QR
qr-saved = Guardado en { $path }
contact-qr-load = Cargar código QR
contact-qr-invalid = Esta imagen no contiene un código QR.

a11y-enter-sends = Enter envía el mensaje
a11y-enter-sends-hint = Si está desactivado, Enter crea una línea nueva (Shift+Enter siempre).
a11y-high-contrast = Alto contraste
a11y-high-contrast-hint = Colores y bordes más fuertes.
a11y-large-targets = Botones más grandes
a11y-large-targets-hint = Objetivos táctiles más grandes para personas con limitaciones motrices.
a11y-notifications = Notificaciones
a11y-notifications-hint = Muestra una notificación del sistema cuando llega un mensaje y la aplicación está en segundo plano.
a11y-read-aloud = Leer mensajes en voz alta
a11y-read-aloud-hint = Los mensajes nuevos se leen con la síntesis de voz del sistema.
a11y-read-message = Leer en voz alta
a11y-secure-screen = Bloquear capturas de pantalla
a11y-secure-screen-hint = Oculta el contenido en capturas y en la vista previa de apps recientes (FLAG_SECURE). Se aplica al volver a la app.
chat-copy = Copiar
chat-edit = Editar
chat-edited = editado
chat-record-stop = Detener grabación
chat-reply = Responder
chat-voice = Mensaje de voz
me-accessibility = Accesibilidad
me-updates = Actualizaciones
notify-test = Enviar notificación de prueba
search-contacts = Contactos
search-empty = Sin resultados.
search-messages = Mensajes
search-placeholder = Buscar contactos y mensajes…
search-title = Buscar
update-available = La versión {$version} está disponible.
update-check = Buscar actualizaciones
update-checking = Buscando actualizaciones…
update-current = Versión instalada: {$version}
update-error = No se pudo comprobar o descargar la actualización.
update-latest = Ya tienes la última versión.
update-ready = Descargada y verificada. ¿Instalar y reiniciar?
update-restart = Instalar y reiniciar
code-wrap = Ajustar líneas
code-unwrap = Sin ajuste

chat-files = Archivos
files-images = Fotos
files-videos = Vídeos
files-audio = Audio
files-documents = Documentos
files-empty = Aún no hay archivos en esta conversación.
files-download = Descargar

invites-title = Notificaciones
invites-empty = No hay invitaciones pendientes.
invite-from = Invitación de { $name }
invite-accept = Aceptar
invite-decline = Rechazar

disappearing = Mensajes efímeros
disappearing-hint = Los mensajes de este chat desaparecen tras el tiempo elegido (en ambos lados si ambos lo activan).
disappearing-off = Desactivado
disappearing-1h = 1 hora
disappearing-24h = 24 horas
disappearing-7d = 7 días

chat-play = Reproducir

feedback-title = Comentarios
feedback-hint = Errores e ideas van directo a nuestro GitHub.
feedback-open = Reportar algo
feedback-type = Tipo
feedback-type-bug = Error
feedback-type-feature = Función
feedback-type-other = Otro
feedback-subject = Asunto
feedback-body = Descripción
feedback-diagnostics = Adjuntar diagnóstico
feedback-diagnostics-hint = La versión, plataforma e idioma se añaden al informe.
feedback-open-github = Abrir en GitHub

contact-block = Bloquear
contact-unblock = Desbloquear

preview-title = Vista previa
preview-them = ¡Hola! ¿Qué tal?
preview-me = Genial: así se verá el chat.
me-theme-hint = El tema cambia los colores de toda la app: la vista previa de arriba se actualiza al momento.

app-lock = Bloqueo de la app
app-lock-hint = Protege la app con un PIN. El cifrado de la base de datos es independiente.
app-lock-on = El bloqueo está activado.
app-lock-off = Desactivado
app-lock-timeout = Bloquear tras
app-pin = PIN (4-8 dígitos)
app-pin-confirm = Repite el PIN
app-pin-set = Establecer PIN
app-pin-remove = Quitar bloqueo
app-pin-too-short = El PIN debe tener 4-8 dígitos.
app-pin-mismatch = Los PIN no coinciden.
app-locked-title = App bloqueada
app-locked-sub = Introduce tu PIN para continuar.
app-pin-wrong = PIN incorrecto.
app-unlock = Desbloquear

presence-online = En línea
presence-just-now = Visto por última vez ahora mismo
presence-last-seen = Visto por última vez hace { $time }
chats-mark-read = Marcar como leído
attach-media = Foto o vídeo
attach-file = Archivo
attach-location = Ubicación
app-unlock-biometric = Desbloquear con huella

media-unavailable = Attachment unavailable
poll-new = Nueva encuesta
poll-question = Pregunta
poll-option = Opción { $n }
poll-add-option = Añadir opción
poll-create = Crear encuesta
poll-votes = Votos: { $n }

settings-security = Security

settings-functionality = Features

settings-about = About

settings-help = Help

settings-developer = Developer mode

privacy-notifications = Notifications

privacy-notifications-hint = Show notifications for new messages.

privacy-secure-screen = Secure screen

privacy-secure-screen-hint = Block screenshots and app switcher preview.

compression-title = Compression settings

compression-sub = Default for photos: WebP lossless. You can change profile or disable compression.

compression-global-off = Disable compression globally

compression-global-off-hint = All files without compression (no quality loss, no space savings)

compression-images = Photos / GIFs

compression-images-enable = Enable image compression

compression-images-enable-hint = Large images are reduced before sending

compression-video = Video (MP4)

compression-video-hint = Setting saved (video compression: planned)

compression-other = Other files (text, code)

compression-other-hint = Setting saved (zstd for text/code: planned)

compression-profile-lossless = Lossless WebP

compression-profile-webp80 = WebP 80%

compression-profile-avif = AVIF (max)

compression-video-quality = Quality (CRF 18)

compression-video-balanced = Balanced (CRF 28)

compression-video-savings = Savings (CRF 32)

compression-other-zstd = zstd

compression-other-off = Off

# Avatar
me-avatar-change = Cambiar avatar
me-avatar-remove = Eliminar avatar
compression-avatar = Foto de perfil
compression-avatar-enable = Comprimir avatar (WebP lossless)
compression-avatar-enable-hint = Las fotos de perfil se reducen y se guardan como WebP sin pérdida. Puedes desactivarlo para la foto de perfil.

security-title = Security

security-app-lock = App lock (PIN)

security-app-lock-hint = PIN and auto-lock. Detailed settings are also in Privacy.

functionality-title = Functionality

about-title = About app

about-desc = FearlessChat — private messenger (Rust + Dioxus + Nym + MLS).

help-title = Help

help-1 = • No messages? Check network status (Nym) and contact address.

help-2 = • Voice note issue? Check microphone permission and try again.

help-3 = • Bug/idea: use “Report bug / idea” or GitHub Issues.

help-4 = • Backup: export database in Data section.

devmode-title = Developer mode

devmode-sub = Diagnostic tools for developers/tests.
