locale-name = Português (Brasil)
settings = Configurações

profile = Perfil
    .avatar = Foto de perfil
    .avatar-change = Trocar foto de perfil
    .avatar-remove = Remover foto de perfil
    .status-online = Ativo agora

chat-last-seen = { $minutes ->
    [0] Ativo agora mesmo
    [1] Ativo há um minuto
   *[other] Ativo há { $minutes } minutos
}

copy = Copiar
copied = Copiado

account = Conta
appearance = Aparência

# --- navegação ---
nav-chats = Conversas
nav-contacts = Contatos
nav-discover = Descobrir
nav-communities = Comunidades
nav-me = Eu

# --- comum ---
common-cancel = Cancelar
common-save = Salvar
common-back = Voltar

# --- primeira execução ---
onboarding-badge = Privado. Sem servidor. Grátis.
onboarding-title = Sua identidade é sua
onboarding-sub = O FearlessChat é um mensageiro local: os dados ficam neste dispositivo e as mensagens passam pela mixnet Nym. Crie sua primeira identidade para começar.
onboarding-name = Como devemos te chamar?
onboarding-name-ph = ex. Alex
onboarding-create = Criar identidade
onboarding-note = Sem e-mail, telefone ou senha. Você pode ter várias identidades e alternar entre elas.

# --- conversas ---
chats-title = Conversas
chats-empty-title = Silêncio…
chats-empty-body = Você ainda não tem conversas. Adicione um contato pelo endereço Nym dele — o seu fica em Contatos.
chats-add = Adicionar contato
chats-you-prefix = Você:

# --- conversa ---
chat-private = Conversa privada pela mixnet
chat-preview-mode = Prévia sem mixnet
chat-placeholder = Escreva uma mensagem…
chat-send = Enviar
chat-empty = O começo da conversa de vocês. Diga algo gentil.
chat-delivery-pending = enviando…
chat-delivery-sent = entregue à mixnet
chat-delivery-failed = falha no envio
chat-delivery-local = apenas local (prévia)

# --- contatos ---
contacts-title = Contatos
contacts-your-address = Seu endereço Nym
contacts-your-address-hint = Compartilhe este endereço ou o QR code com quem você quer conversar. O endereço pertence a este dispositivo, não a uma conta na nuvem.
contacts-address-loading = O endereço aparece quando a mixnet conectar.
contacts-copy-address = Copiar endereço
contacts-list-title = Seus contatos
contacts-empty = Nenhum contato nesta identidade. Adicione alguém pelo endereço Nym ou deixe a pessoa escanear seu QR code.
contacts-add = Adicionar contato
contacts-delete = Remover contato
contacts-note = Nota

contact-add-title = Novo contato
contact-name = Nome
contact-name-ph = ex. Ola
contact-address = Endereço Nym ou convite
contact-address-ph = souls://chat/… ou o endereço puro
contact-address-hint = Você pode colar o convite inteiro — o app extrai o endereço.
contact-note-ph = Nota (opcional)
contact-err-invalid = Isso não parece um endereço Nym válido.
contact-err-duplicate = Esse contato já existe nesta identidade.

# --- descobrir / Iskra ---
discover-title = Descobrir
discover-badge = Módulo de namoro • prévia
discover-demo-title = Encontros sem servidor central
discover-demo-body = Abaixo uma prévia funcional do baralho com perfis de demonstração. Na versão completa os perfis de encontro são uma camada opcional sobre a identidade, e matches e conversa passam pela mixnet.
discover-like = Curtir
discover-pass = Passar
discover-liked-note = Curtida salva (demo). Matches e conversa chegam com o módulo.
discover-end-title = Por enquanto é isso
discover-end-body = Foi uma prévia do baralho. No módulo real os perfis vêm de pessoas que compartilharam a ficha de propósito.
discover-again = Começar de novo
discover-progress = Perfil { $current } de { $total }

# --- comunidades ---
communities-title = Comunidades
communities-status = Em projeto
communities-lead = A parte pública do FearlessChat sobre protocolos abertos — sem servidor para manter.
communities-nostr-title = Perfil portátil (Nostr)
communities-nostr-body = Sua identidade é um par de chaves. Perfil, seguidores e posts você leva para qualquer app Nostr — inclusive daqui, sem pedir permissão.
communities-groups-title = Grupos e canais
communities-groups-body = Comunidades moderadas localmente pelos membros, com criptografia ponta a ponta nas conversas privadas. Sem censor global e sem ponto único de falha.
communities-media-title = Mídia
communities-media-body = Fotos e arquivos não passam pela mixnet. Serão cifrados no dispositivo e guardados fora dele — pela mixnet vai só o ponteiro e a chave.
communities-note = Escopo e ordem do trabalho: docs/ARCHITECTURE.md.

# --- carteira ---
wallet-title = Carteira
wallet-status = Em projeto
wallet-lead = Pagamentos P2P sem intermediário — planejados como Lightning não custodial (Nostr Wallet Connect / LNURL). O app nunca guarda seu dinheiro.
wallet-lightning-title = Pagamentos e gorjetas
wallet-lightning-body = Pagar e receber pela sua própria carteira Lightning. Sem saldo no FearlessChat, sem fundos travados.
wallet-legal-title = Antes de isso valer de verdade
wallet-legal-body = Intermediar pagamentos traz obrigações regulatórias (KYC/AML), impostos e regras das lojas de apps. Primeiro a decisão jurídica, depois o código — nada de saldos falsos.
wallet-note = Detalhes e decisões abertas: docs/ARCHITECTURE.md, seção “Pagamentos”.
wallet-row = Carteira
wallet-row-sub = Pagamentos P2P — em breve

# --- eu / perfil ---
me-title = Eu
me-identity = Sua identidade
me-identities = Identidades
me-add-identity = Adicionar identidade
me-edit = Editar perfil
me-name = Nome
me-bio = Sobre mim
me-bio-ph = Algumas palavras sobre você (opcional)
me-save = Salvar perfil
me-saved = Salvo
me-verified = Verificada
me-not-verified = Não verificada
me-verification-title = Verificação de identidade
me-verification-status = Em preparação
me-verification-body = O selo “verified” só aparece depois que um emissor confiável (ex. mObywatel / eIDAS) checar seu documento, e será assinado criptograficamente. Um campo de perfil não prova nada, então não mostramos nenhum.
me-network = Conexão
me-address-none = O endereço Nym ainda não está pronto.
me-local-title = Seus dados ficam aqui
me-local-body = Identidades, contatos e histórico ficam só neste dispositivo. Não há servidor FearlessChat, conta na nuvem nem cópia fora do seu controle.
me-about = FearlessChat 0.2.0 • Rust + Dioxus + mixnet Nym

# --- adicionar identidade ---
identity-add-title = Nova identidade
identity-name-ph = ex. Alex — pessoal
identity-create = Criar identidade

qr-error = Não foi possível gerar o QR code.

# --- estado da rede ---
net-starting = Iniciando…
net-connecting = Conectando…
net-ready = Conectado
net-error = Desconectado
net-preview = Prévia

# --- dias ---
day-today = Hoje
day-yesterday = Ontem

# --- modal / conversa ---
modal-close = Fechar
chat-not-found = Conversa não encontrada
contacts-delete-confirm = Remover o contato “{ $name }” junto com o histórico? Isso não pode ser desfeito.

# --- E2EE / MLS ---
e2ee-ready = Criptografado ponta a ponta (MLS)
e2ee-waiting = Esperando o outro lado — as mensagens vão aguardar.
e2ee-retry = Tentar de novo

# --- hub de serviços / descobrir ---
discover-hub-lead = Ative os serviços que quer ter à mão. A barra inferior muda junto.
service-dating = Namoro
service-dating-desc = Baralho de perfis, curtidas e matches. Camada opcional sobre sua identidade.
service-social = Comunidades
service-social-desc = Perfis públicos, posts e grupos em protocolos abertos (Nostr / MLS).
service-auctions = Leilões
service-inpost = InPost
service-auctions-desc = Comprar e vender sem intermediário. Módulo em preparação.
service-inpost-desc = Encomendas e armários. Serviço externo planejado.
service-ready = Disponível
service-soon = Em breve
service-open = Abrir
service-enable = Ativar
service-back = Voltar aos serviços
service-planned-title = Em preparação
service-planned-body = Este módulo ainda não tem função. Em vez de uma simulação mostramos o plano em docs/ARCHITECTURE.md.
service-about-title = Sobre o módulo
service-about-body = Escopo e ordem do trabalho: docs/ARCHITECTURE.md no repositório.

svc-dating-deck = Baralho
svc-dating-liked = Curtidas
svc-about = Info
svc-social-feed = Canais
svc-auctions-screen = Leilões
svc-inpost-screen = Encomendas
discover-liked-empty = Você ainda não curtiu nada.

# --- eu / configurações ---
me-settings-sub = Identidades, tema, idioma e privacidade.
me-identities-hint = Toque uma identidade para editar. Segure para alternar.
me-theme = Tema
me-language = Idioma
me-language-hint = Traduções que faltam são completadas em inglês.
identity-edit-title = Editar identidade

theme-deep-dark = Deep Dark
theme-midnight = Midnight
theme-ocean = Ocean
theme-forest = Forest
theme-sunset = Sunset
theme-light = Light

# --- conversa: extensões ---
chat-self-sub = Notas só neste dispositivo
chat-self-banner = Esta é uma conversa consigo mesmo — nada sai deste dispositivo.
chat-emoji = Emoji
chat-attach = Anexar arquivo
chat-file-too-big = Arquivo grande demais (limite de 32 KB pela mixnet).
chat-file-open = Abrir

service-disable = Desativar

chat-wallpaper = Fundo da conversa
wall-default = Padrão
wall-aurora = Aurora
wall-dusk = Crepúsculo
wall-mint = Menta
wall-rose = Rosa
wall-amber = Âmbar

me-stats = Conversas neste dispositivo
me-stats-hint = O tamanho inclui o conteúdo das mensagens e anexos do banco local.
me-stats-line = { $count ->
    [one] { $count } mensagem • { $size }
   *[other] { $count } mensagens • { $size }
}

# --- uzupełnienie tłumaczeń ---
settings-account = Conta
settings-appearance = Aparência
settings-language = Idioma
settings-privacy = Privacidade e segurança
settings-accessibility = Acessibilidade
settings-data = Dados
me-accent = Cor de destaque
me-accent-hint = Recolore botões, selos e gradientes em todos os temas.
me-accent-default = Padrão do tema
me-reset = Redefinir
chats-filter-all = Todas
chats-filter-unread = Não lidas
chats-filter-people = Pessoas
chats-filter-empty = Nada corresponde ao filtro.
chats-section-notes = Notas
chats-section-people = Pessoas
chats-self-tag = Você
wall-custom = Cor personalizada
discover-block = Bloquear
discover-swipe-hint = Arraste o cartão para a esquerda ou para a direita.
people-meet-title = Conhecer pessoas
people-meet-body = Conversas aleatórias (tipo Omegle) precisam de um ponto de encontro onde duas pessoas online se acham. Plano: um lobby em um relay aberto + sinalização pela mixnet, com áudio/vídeo direto P2P (WebRTC).
people-block-title = Bloqueios
people-block-body = Uma pessoa bloqueada não volta ao baralho nem às conversas. O bloqueio funciona por identidade e, no futuro, por um documento verificado.
people-block-tag = bloqueio • identidade
people-note = Plano completo: docs/ARCHITECTURE.md.
settings-all = Tudo
settings-all-hint = Todas as configurações em um só lugar. Escolha uma aba acima para filtrar.
me-surname = Sobrenome
me-identity-delete = Excluir identidade
me-identity-delete-confirm = Excluir a identidade “{ $name }”? Contatos, chaves e todo o histórico serão apagados. Isso não pode ser desfeito.
me-sensitive = Dados sensíveis
me-sensitive-local = apenas local
me-sensitive-hint = Guardados só no banco deste dispositivo (nunca enviados à rede). Não informe CVV nem PIN.
me-sensitive-empty = Nada guardado ainda.
me-sensitive-label = Rótulo (ex. documento)
me-sensitive-value = Valor
me-sensitive-add = Salvar localmente
me-controls = Controles
privacy-block-gifs = Bloquear GIFs de desconhecidos
privacy-block-gifs-hint = GIFs de quem não está nos seus contatos aparecem como link simples (proteção contra ataques com mídia).
privacy-reduce-motion = Reduzir animações
privacy-reduce-motion-hint = Desativa animações e transições — economiza bateria em aparelhos mais fracos.
privacy-compact = Layout compacto
privacy-compact-hint = Espaçamento menor, mais conteúdo na tela.
me-security = Segurança
me-security-e2ee = Criptografia das mensagens
me-security-mls = as chaves ficam nos seus dispositivos
me-security-ciphersuite = Cipher suite
me-security-transport = Transporte
me-security-groups = Conversas cifradas prontas
me-security-local = Banco local
me-security-local-value = arquivo binário no dispositivo, sem criptografia em repouso
me-security-note = O status vem dos dados atuais. A criptografia ponta a ponta protege o conteúdo em trânsito; cifrar o banco com senha é o próximo passo.
story-yours = Seu story
story-new-title = Novo story
story-body = Conteúdo
story-body-ph = O que você quer mostrar por um tempo?
story-ttl = Visível por
story-ttl-15m = 15 min
story-ttl-1h = 1 hora
story-ttl-6h = 6 horas
story-ttl-24h = 24 horas
story-ttl-48h = 48 horas
story-ttl-7d = 7 dias
story-publish = Publicar
story-expired = expirou
story-expires-in = Expira em { $time }
common-delete = Excluir
common-close = Fechar
chats-section-groups = Grupos (MLS)
chats-groups-hint = Toda conversa com MLS estabelecido é um grupo criptográfico. Grupos com várias pessoas: planejado.
chat-wall-too-big = O arquivo de fundo é grande demais (limite de 2 MB).
chat-media-expand = Ampliar
wall-media = Papel de parede de arquivo
wall-pick-image = Imagem
wall-pick-video = Vídeo
wall-clear = Remover fundo
call-audio = Chamada de áudio
call-video = Chamada de vídeo
call-preview-ok = Câmera e microfone funcionando.
call-preview-err = Não foi possível iniciar câmera/microfone: { $error }
call-preview-wait = Iniciando prévia...
call-note = Isto é uma prévia local. Uma chamada P2P com a outra pessoa precisa de sinalização WebRTC e está em preparação.
wallet-add-card = Adicionar cartão
wallet-card-default = Meu cartão
wallet-cards-empty = Nenhum cartão salvo ainda.
wallet-card-label = Rótulo
wallet-card-number = Número do cartão
wallet-card-expiry = Válido até (MM/AA)
wallet-card-save = Salvar cartão
service-blog = Blog
service-blog-desc = Posts sobre privacidade, recursos e o rumo do app.
service-news = Notícias
service-news-desc = Atualizações curtas do projeto, da rede e de segurança.
svc-blog-posts = Posts
svc-news-feed = Notícias
service-demo-note = Conteúdo de demonstração — mostra o layout. Um feed real chega com a rede.
blog-read-more = Ler mais
chats-filter-groups = Grupos
chats-section-channels = Canais
groups-new = Novo grupo
groups-create = Criar grupo
groups-name = Nome
groups-members = Membros
groups-no-contacts = Adicione um contato primeiro - um grupo precisa de membros.
channels-new = Novo canal
channels-create = Criar canal
channels-subscribers = Inscritos
channel-readonly = Só o dono pode publicar
channel-readonly-note = Você é inscrito neste canal - pode ler, não publicar.
chat-channel-sub = Canal · somente leitura
chat-channel-owner-sub = Canal · você publica
chat-group-sub = Grupo · { $count } membros
e2ee-group = Cifrado separadamente para cada membro (MLS)
svc-dating-people = Pessoas
me-font-size = Tamanho da fonte
me-font-size-hint = Ajusta a interface inteira - prático em telas pequenas.

chats-group-tag = Grupo
chats-channel-tag = Canal

# --- hasło bazy ---
lock-title = Banco de dados bloqueado
lock-sub = Digite sua senha para desbloquear as conversas.
lock-password = Senha
lock-unlock = Desbloquear
lock-wrong = Senha incorreta. Tente de novo.
db-security = Proteção do banco de dados
db-security-hint = Todo o banco (identidades, chaves, conversas) é criptografado com ChaCha20-Poly1305 usando uma chave derivada da sua senha. Sem ela, os dados não podem ser lidos.
db-status-encrypted = Criptografado
db-status-plain = Sem senha
db-password = Nova senha (mín. 8 caracteres)
db-password-confirm = Repita a senha
db-set = Definir senha
db-change = Alterar senha
db-remove = Remover senha
db-lock-now = Bloquear agora
db-saved = Senha definida. Ela será pedida após reiniciar.
db-removed = Senha removida – o banco será salvo sem criptografia.
db-mismatch = As senhas não coincidem.
db-too-short = A senha precisa ter pelo menos 8 caracteres.
db-failed = Não foi possível salvar a senha.
db-warn = Atenção: esquecer a senha significa perder os dados – não há cópia da chave.

# --- podgląd mediów i plików ---
common-collapse = Recolher
chat-text-expand = Ver texto completo
wall-pick-file = Escolher arquivo
chat-zoom-in = Ampliar
chat-zoom-out = Reduzir
chat-zoom-reset = Redefinir zoom
chat-media-save = Salvar
file-from = { $name } · { $time }

# --- dodawanie członków ---
groups-add-member = Adicionar pessoa
groups-add = Adicionar

# --- eksport/import i czcionka ---
chats-filter-channels = Canais
me-font-smaller = Letra menor
me-font-bigger = Letra maior
transfer-title = Backup das conversas
transfer-hint = Exporte as conversas com mídia para um único arquivo binário ou importe-as em outro dispositivo.
transfer-export = Exportar
transfer-export-all = Exportar tudo
transfer-import = Importar
transfer-scope-all = Todas as conversas
transfer-scope-chat = Esta conversa
transfer-password = Senha do arquivo (opcional)
transfer-password-hint = Deixe vazio para salvar sem senha.
transfer-download = Baixar arquivo
transfer-import-title = Importar conversas
transfer-file = Arquivo do banco
transfer-decode = Ler arquivo
transfer-pick-chats = Escolha as conversas para importar
transfer-import-selected = Importar selecionadas
transfer-done = Conversas importadas: { $count }
transfer-no-file = Escolha um arquivo primeiro.
transfer-bad-password = Não foi possível ler o arquivo (senha errada ou arquivo danificado).
transfer-export-done = Arquivo pronto para baixar.

# --- serwery społeczności ---
server-new = Novo servidor
server-create = Criar servidor
server-channels = Canais
server-channels-count = Canais: { $count }
server-new-channel = Novo canal
server-kind-text = Texto
server-kind-announce = Anúncios
server-empty = Ainda não há servidores. Crie o primeiro.
server-delete-confirm = Excluir o servidor “{ $name }”? Os canais continuam como conversas normais.
server-permissions-hint = Permissões: o dono cria canais e exclui o servidor; em “Anúncios” só o dono publica, nos canais “Texto” todos os membros escrevem.
server-open = Abrir
server-owner-tag = Dono
server-no-channels = Ainda não há canais.
server-channel-kind = Tipo de canal
server-channel-readonly-hint = Aqui só o dono publica.
server-channel-text-hint = Todos os membros escrevem.

chat-delete-message = Excluir mensagem
common-saved = Salvo

me-material = Material da superfície
me-material-hint = A aparência de cartões, balões e barra de navegação.
material-default = Padrão
material-matte = Fosco
material-glass = Vidro líquido
language-default = Padrão ({ $language })
material-frosted = Vidro fosco
material-noir = Vidro preto

thought-placeholder = O que está acontecendo?
thought-send = Compartilhar

qr-save = Salvar código QR
qr-saved = Salvo em { $path }
contact-qr-load = Carregar código QR
contact-qr-invalid = Esta imagem não contém um código QR.

a11y-enter-sends = Enter envia a mensagem
a11y-enter-sends-hint = Quando desativado, Enter cria uma nova linha (Shift+Enter sempre).
a11y-high-contrast = Alto contraste
a11y-high-contrast-hint = Cores e bordas mais fortes.
a11y-large-targets = Botões maiores
a11y-large-targets-hint = Alvos de toque maiores para pessoas com limitações motoras.
a11y-notifications = Notificações
a11y-notifications-hint = Mostra uma notificação do sistema quando uma mensagem chega e o aplicativo está em segundo plano.
a11y-read-aloud = Ler mensagens em voz alta
a11y-read-aloud-hint = Mensagens novas são faladas pela síntese de voz do sistema.
a11y-read-message = Ler em voz alta
a11y-secure-screen = Bloquear capturas de tela
a11y-secure-screen-hint = Oculta o conteúdo nas capturas e na prévia dos apps recentes (FLAG_SECURE). Vale ao voltar ao app.
chat-copy = Copiar
chat-edit = Editar
chat-edited = editado
chat-record-stop = Parar gravação
chat-reply = Responder
chat-voice = Mensagem de voz
me-accessibility = Acessibilidade
me-updates = Atualizações
notify-test = Enviar notificação de teste
search-contacts = Contatos
search-empty = Nenhum resultado.
search-messages = Mensagens
search-placeholder = Pesquisar contatos e mensagens…
search-title = Pesquisar
update-available = A versão {$version} está disponível.
update-check = Verificar atualizações
update-checking = Verificando atualizações…
update-current = Versão instalada: {$version}
update-error = Não foi possível verificar ou baixar a atualização.
update-latest = Você tem a versão mais recente.
update-ready = Baixada e verificada. Instalar e reiniciar?
update-restart = Instalar e reiniciar
code-wrap = Quebrar linhas
code-unwrap = Sem quebra

chat-files = Arquivos
files-images = Fotos
files-videos = Vídeos
files-audio = Áudio
files-documents = Documentos
files-empty = Nenhum arquivo nesta conversa ainda.
files-download = Baixar

invites-title = Notificações
invites-empty = Nenhum convite pendente.
invite-from = Convite de { $name }
invite-accept = Aceitar
invite-decline = Recusar

disappearing = Mensagens temporárias
disappearing-hint = As mensagens desta conversa desaparecem após o tempo escolhido (nos dois lados se ambos ativarem).
disappearing-off = Desativado
disappearing-1h = 1 hora
disappearing-24h = 24 horas
disappearing-7d = 7 dias

chat-play = Reproduzir

feedback-title = Feedback
feedback-hint = Bugs e ideias vão direto para o nosso GitHub.
feedback-open = Reportar algo
feedback-type = Tipo
feedback-type-bug = Bug
feedback-type-feature = Recurso
feedback-type-other = Outro
feedback-subject = Assunto
feedback-body = Descrição
feedback-diagnostics = Anexar diagnóstico
feedback-diagnostics-hint = Versão, plataforma e idioma são adicionados ao relatório.
feedback-open-github = Abrir no GitHub

contact-block = Bloquear
contact-unblock = Desbloquear

preview-title = Prévia
preview-them = Oi! Tudo bem?
preview-me = Ótimo – é assim que o chat vai ficar.
me-theme-hint = O tema muda as cores do app inteiro – a prévia acima atualiza ao vivo.

app-lock = Bloqueio do app
app-lock-hint = Proteja o app com um PIN. A criptografia do banco é independente.
app-lock-on = O bloqueio está ativado.
app-lock-off = Desativado
app-lock-timeout = Bloquear após
app-pin = PIN (4-8 dígitos)
app-pin-confirm = Repita o PIN
app-pin-set = Definir PIN
app-pin-remove = Remover bloqueio
app-pin-too-short = O PIN deve ter 4-8 dígitos.
app-pin-mismatch = Os PINs não coincidem.
app-locked-title = App bloqueado
app-locked-sub = Digite o PIN para continuar.
app-pin-wrong = PIN incorreto.
app-unlock = Desbloquear

presence-online = Online
presence-just-now = Visto por último agora
presence-last-seen = Visto por último há { $time }
chats-mark-read = Marcar como lido
attach-media = Foto ou vídeo
attach-file = Arquivo
attach-location = Localização
app-unlock-biometric = Desbloquear com digital

media-unavailable = Attachment unavailable
poll-new = Nova enquete
poll-question = Pergunta
poll-option = Opção { $n }
poll-add-option = Adicionar opção
poll-create = Criar enquete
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
me-avatar-change = Mudar avatar
me-avatar-remove = Remover avatar
compression-avatar = Foto de perfil
compression-avatar-enable = Comprimir avatar (WebP lossless)
compression-avatar-enable-hint = As fotos de perfil são redimensionadas e salvas como WebP sem perdas. Você pode desativar isso para a foto de perfil.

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
