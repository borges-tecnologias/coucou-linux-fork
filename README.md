<div align="center">

<img src="NotchBuddy/Assets.xcassets/AppIcon.appiconset/icon_256x256.png" width="96" alt="Ícone do Coucou">

# Coucou

**Um amiguinho que mora no notch do seu Mac — ou no topo da tela no Windows e no Linux — e fica de olho nas sessões dos seus agentes de programação com IA. E agora no seu celular também: iPhone e Android.**

Aprove permissões, acompanhe seus agentes trabalhando, solte um arquivo, converse com o Claude — tudo sem sair do que você está fazendo. Saiu de perto do Mac? O Mochi vai com você para o iPhone: Tela Bloqueada, Dynamic Island, widgets, Siri.

**Novo na 0.4: o Coucou é um app de verdade no Mac.** Segure uma tecla em qualquer lugar, fale, solte: suas palavras são coladas onde você digita, como no Wispr Flow — grátis, código aberto e offline com o Parakeet. Grave suas chamadas sem nenhum bot na reunião e receba a transcrição, o resumo e as tarefas.

<a href="https://louisraille.fr/botan"><img src="docs/media/botan.svg" width="40" alt="Botan"></a>

**Novidade: Botan. O Mochi está saindo do notch.** O Botan se prende na parte de trás do seu iPhone. **[Entre na lista de fundadores ↗](https://louisraille.fr/botan)**

[![Botan: founders list open](https://img.shields.io/badge/Botan-founders%20list%20open-FF5A24)](https://louisraille.fr/botan)
[![Version](https://img.shields.io/github/v/release/Louis-CFM/coucou?filter=v*&label=version&color=0A84FF)](https://github.com/Louis-CFM/coucou/releases)
![macOS 15+](https://img.shields.io/badge/macOS-15%2B-black?logo=apple)
![iOS 18+](https://img.shields.io/badge/iOS-18%2B-black?logo=apple)
![Android 11+](https://img.shields.io/badge/Android-11%2B-3DDC84?logo=android&logoColor=white)
![Windows 10/11](https://img.shields.io/badge/Windows-10%2F11-0078D4?logo=windows&logoColor=white)
![Linux](https://img.shields.io/badge/Linux-AppImage%20%7C%20deb%20%7C%20rpm-FCC624?logo=linux&logoColor=black)
![Swift 6](https://img.shields.io/badge/Swift-6-F05138?logo=swift&logoColor=white)
![SwiftUI](https://img.shields.io/badge/SwiftUI-native-0A84FF)
![Tauri 2](https://img.shields.io/badge/Tauri-2-FFC131?logo=tauri&logoColor=black)
![Code: MIT](https://img.shields.io/badge/code-MIT-green)
![GitHub stars](https://img.shields.io/github/stars/Louis-CFM/coucou?style=social)

<img src="docs/media/demo.gif" width="760" alt="Coucou em ação">

</div>

---

## Por quê

Alguns estúdios exibiram companheiros de notch lindíssimos… e nunca deixaram ninguém usá-los.
**O Coucou é a versão aberta.** Cada linha de código é open source sob a Licença MIT: leia, faça um fork, aprenda com ele. O nome Coucou, o Mochi e os sons continuam © Louis Raillé (veja [Licença](#licença)).

Conheça o **Mochi**: um quadradinho arredondado e fofo, de olhos grandes, que sai do notch, dá tchau, segue o cursor com os olhos, fica irritado quando você o cutuca (e tonto se você insistir) e avisa no instante em que o Claude Code precisa de você.

## Botan: o Mochi na vida real

<a href="https://louisraille.fr/botan"><img src="docs/media/botan.svg" width="64" alt="Botan" align="right"></a>

O Mochi está saindo do notch. O **Botan** é meu próximo projeto: ele se prende na parte de trás do seu iPhone, e estou construindo em público.

A lista de fundadores está aberta: entre para acompanhar a construção e saber de tudo primeiro. **[Entre para os fundadores ↗](https://louisraille.fr/botan)**

## Coucou no Mac: ditado, notas, uma janela

<div align="center">
<img src="docs/media/hub-dictation.png" width="760" alt="A janela do Coucou: a página Ditado com os ditados de hoje, palavras ditadas, velocidade e dias seguidos">
</div>

Desde a 0.4, o Coucou tem sua própria janela e fica no Dock. À esquerda, o **Flow** — tudo sobre a sua voz — e o **Notch**, todos os ajustes da ilha. *(macOS, build do GitHub)*

- 🎙️ **Ditado do Flow** — segure uma tecla em qualquer lugar do Mac (⌥ direito por padrão, ou fn, ⌘ direito ou ⌃ direito), fale, solte: suas palavras são coladas onde você digita, em qualquer app. Dois toques rápidos para mãos livres (ou um, com um ajuste), Esc para cancelar, ⌃⌘V para colar o último de novo. Sua área de transferência volta ao que tinha.
- 💊 **A pílula** — uma pequena pílula translúcida na parte de baixo da tela (ou na borda esquerda ou direita). Passe o mouse para ver uma barra de ferramentas: ditar, gravar uma chamada, abrir o Coucou. Enquanto você fala, o Mochi escuta e nove pontinhos acompanham sua voz.
- 🦜 **Parakeet, offline** — rode o Parakeet da NVIDIA no Neural Engine do seu Mac via [FluidAudio](https://github.com/FluidInference/FluidAudio): mais preciso, 25 idiomas, nada sai do seu Mac. Um clique para baixar (cerca de 650 MB), só Apple silicon. Até lá, usa o reconhecimento do próprio Mac.
- ✍️ **Suas palavras, do seu jeito** — um dicionário de nomes que o Coucou sempre escreve certo, substituições, trechos (diga uma frase curta, cole um texto inteiro) e uma revisão opcional pelo Claude, no seu plano Claude via Claude Code ou com sua própria chave: como foi dito, natural ou caprichado, por app.
- 📝 **Notetaker** — clique em Gravar uma chamada: o Coucou grava seu microfone e o que o Mac toca, nenhum bot entra na chamada. Depois você recebe a transcrição pessoa por pessoa, um resumo, os pontos principais e as tarefas, escritos pelo Claude com sua chave ou pelo Apple Intelligence no seu Mac. O áudio é apagado assim que a transcrição fica pronta. Avise às pessoas da chamada que você está gravando.
- 📊 **Estatísticas** — palavras ditadas, tempo economizado, palavras por minuto, dias seguidos e os apps em que você dita. Contados no seu Mac, nunca enviados a lugar nenhum.

<table>
<tr>
<td width="33%"><img src="docs/media/hub-statistics.png" alt="Estatísticas: palavras ditadas, tempo economizado, velocidade, palavras por dia e onde você dita"></td>
<td width="33%"><img src="docs/media/hub-styles.png" alt="Estilos: uma revisão opcional pelo Claude, como foi dito, natural ou caprichado, por app"></td>
<td width="33%"><img src="docs/media/hub-settings.png" alt="Ajustes: a tecla a segurar, onde fica a pílula, mãos livres, colar de novo e cancelar"></td>
</tr>
</table>

Desde a 0.7, mais duas seções *(macOS, build do GitHub)*:

- 🧠 **Memória** — o Coucou lembra das suas sessões do Claude Code e das suas conversas com o Claude: pesquise nelas, sobrevoe seus projetos como uma galáxia, veja as tarefas que você vive pedindo ao Claude (e transforme-as em skills) e quais memórias mais ajudam. O Claude Code também a lê, só o que tem a ver com o que você pede. Só no seu Mac: `npm install -g coucou-brain`, depois `brain index`.
- 🍡 **Mochis** — pequenos agentes que trabalham a partir dessa memória: um resumo matinal do que mudou nos seus projetos, um rascunho de resposta quando chega um e-mail, ou qualquer tarefa que você escrever para eles. Eles só podem escrever, rodam na sua assinatura do Claude via Claude Code, aparecem no notch quando terminam e nunca enviam nada sem o seu clique. Desde a 0.8, nove Mochis prontos também trabalham nos seus repositórios — o Night Shift corrige issues marcadas à noite, o PR Reviewer revisa PRs novos, CI Fixer, Issue Triage, Prod Watch… — cada um na sua própria cópia do repositório, sem rede: um PR em rascunho, uma revisão ou uma resposta esperam o seu clique. Desde a 0.9, o **Coucou Cloud** mantém eles trabalhando enquanto o Mac dorme — todos os Mochis prontos menos o Memory Gardener (sua memória fica no seu Mac), na sua própria chave da Anthropic, US$ 9 por mês; tudo no seu Mac continua grátis. Desde a 0.10, os Mochis trabalham como **equipes com um líder** que reporta por eles, falam com você no **Telegram e no WhatsApp**, o **PR Triage** classifica toda a sua fila de pull requests toda segunda-feira, e você cria seu próprio Mochi em 4 passos ou importa uma equipe da comunidade.
- 📋 **Cópias e Capturas de tela** *(desde a 0.10)* — a Memória guarda os últimos textos que você copia (guarde um, e o Claude pode resumi-lo ou corrigi-lo) e cada captura ⌘⇧S e ⌘⇧2 por 30 dias.

### Planos

Tudo no seu Mac é grátis e open source, para sempre: o notch, seus agentes, o Flow, a Memória e os Mochis, na sua própria assinatura do Claude.

O **Coucou Cloud** mantém seus Mochis trabalhando com o Mac fechado: **US$ 9 por mês**, até 9 Mochis na nuvem, com a IA na sua própria chave da Anthropic (você paga a Anthropic diretamente, o Coucou não cobra nada a mais). Como funciona:

1. No Coucou, **Mochis → Cloud**: entre com o GitHub (um código mostrado no Coucou).
2. Informe sua chave da Anthropic: a nuvem a verifica e depois a guarda criptografada.
3. Instale o app Coucou Cloud nos repositórios em que seus Mochis podem trabalhar.
4. Assine pelo Stripe, no navegador (o Coucou nunca vê seu cartão), e mova um Mochi para a nuvem com o seu interruptor.

O que um Mochi faz continua esperando o seu clique: uma revisão, uma resposta ou um PR em rascunho num branch próprio, nunca no seu branch principal. Cancele com um clique. Os planos Solo, Pro e Max, com a IA incluída e sem chave para configurar, estão chegando.

No Coucou (0.10 ou posterior), clique em **Planos** ao lado do nome do Coucou na janela, ou use o botão **Abrir os planos no Coucou** no [site](https://louis-cfm.github.io/coucou/#plans). Se o Coucou é grátis para você e economiza seu tempo, você também pode [pagar um café para o Mochi](https://buy.stripe.com/dRm6oGbfa7Kqcqs0hxes003) ☕

O ditado do Flow e o Notetaker estão no Mac por enquanto; Windows e Linux são os próximos.

## Recursos

- 🤖 **Claude Code, Cursor, Codex, Gemini CLI, Antigravity, Copilot CLI, Muse Code, OpenCode, Amp, Hermes, Claude Desktop e outros agentes, ao vivo** — veja cada sessão no seu notch: o que ela lê, edita e executa, passo a passo. Marque um payload de hook com `coucou_agent` para dar a qualquer agente sua própria pílula (veja [`docs/AGENTS.md`](docs/AGENTS.md)). Terminou? O Mochi dá um pulinho de alegria.
- Veja o que o Claude está editando, ao vivo no notch: cada modificação de arquivo mostra o nome do arquivo e as contagens +N −M no letreiro; toque para ler o diff completo
- ✅ **Aprove e responda pelo notch** — os pedidos de permissão do Claude Code aparecem com **Permitir / Negar / Sempre**; as perguntas do `AskUserQuestion` mostram as opções direto no notch (escolha única ou múltipla, até 4 perguntas). Um clique, ou "Responder no terminal" para voltar à CLI. O Codex também ganha Permitir / Negar.
- 🧑‍💻 **Vá direto ao terminal certo** — abra a janela exata do terminal de uma sessão *(macOS)*.
- 💬 **Converse com Claude, Gemini, OpenAI, DeepSeek, Qwen, Moonshot ou um modelo local (Ollama / LM Studio)** — clique no nome do modelo acima da caixa de chat para trocar de provedor e escolher um modelo. Provedores na nuvem usam sua própria chave de API; provedores locais se conectam a um servidor rodando no seu Mac. **Sem chave de API? Use sua assinatura**: ative em Ajustes → Chat e o chat passa pela ferramenta oficial de terminal que você já paga, com sua própria conta — Claude Code, Antigravity CLI ou Gemini CLI, Codex CLI (ChatGPT), Cursor CLI ou GitHub Copilot CLI *(build do GitHub, Windows, Linux)*. *(Gemini, OpenAI, DeepSeek, Qwen, Moonshot e modelos locais: macOS)*
- 📈 **Pílula de Portfólio** *(macOS)* — acompanhe suas criptos em 16 redes (Bitcoin, Ethereum, Solana, Polygon, BNB, Avalanche, Arbitrum, Optimism, Base, Dogecoin, Litecoin, TRON, XRP, Cardano, Cosmos, NEAR) e 5 corretoras (Binance, OKX, Bybit, Kraken, Coinbase) no notch. Saldos ao vivo, minigráficos de 7 dias e variação de preço em 24 horas por ativo. Chaves de API somente leitura para corretoras, endereços públicos para carteiras — nada sai do seu Mac.
- 📊 **Uso do plano Claude** *(macOS, build do GitHub)* — uma pequena pílula no cabeçalho do notch mostra seus limites de 5 horas e semanal do plano Claude. Ative em Ajustes → Agentes → Uso do plano. Só planos Pro e Max.
- 📊 **Uso do plano Codex** *(macOS, build do GitHub)* — uma pílula do Codex ao lado mostra seus limites do Codex e quantos resets grátis ainda restam, lidos da Codex CLI. Ative em Ajustes → Agentes → Uso do plano.
- 📋 **Declare as ferramentas que você usa** — abra Ajustes → Pílulas ativas e escolha sua ferramenta de trabalho principal (VS Code, Cursor, Codex ou Antigravity), depois ative até mais 4: Gemini CLI, Anthropic, Google AI, OpenAI, Ollama, LM Studio e integrações de serviços *(macOS)*.
- ✉️ **E-mail no notch** *(build do GitHub no macOS: Apple Mail; Windows: Outlook clássico)* — pesquise em todas as caixas de entrada e filtre (Não lidos, Importantes, Hoje), leia uma mensagem e aja sobre ela: responder, marcar como lida, importante, lixo. Coucou → E-mail organiza as mensagens novas para você com suas regras, palavras proibidas e VIPs, cada ação listada com Desfazer; nada é apagado nunca. Ative **E-mail** no chat e a IA pode preparar um plano — organização, rascunhos de resposta, uma mala direta com a página de um PDF de cada destinatário — que só roda quando você clica em Executar.
- 📎 **Solte um arquivo no notch** — o Mochi vira uma caixa e o engole; depois faça uma pergunta sobre ele ou envie-o por e-mail *(e-mail: macOS, Mail.app)*. No Mac, solte no bloco **AirDrop** para enviá-lo na hora, ou use o menu **…** para Mensagens, Compartilhar, copiar e Finder; vários arquivos vão juntos.
- 🖥️ **Mochi na área de trabalho** — arraste o Mochi para fora da ilha e solte-o na sua área de trabalho: ele flutua como um companheiro de 120 pt, segue o cursor, usa sua roupa, reage aos alertas voando para casa e voltando, e reaparece onde você o deixou na próxima abertura.
- 🪟 **Arraste o Mochi para qualquer janela** — anexe aquela janela como contexto para o Claude *(macOS)*.
- 🔌 **Integrações** — pagamentos do Stripe, workflows do n8n, GitHub (PRs abertos, revisões solicitadas, status de CI), deploys da Vercel, e-mails do Resend, Notion, Cal.com. Cada uma ganha seu próprio Mochizinho colorido.
- 🎵 **Pílula do Apple Music** *(macOS, build do GitHub)* — adicione a pílula do Apple Music em Ajustes → Pílulas ativas para ver o que está tocando e controlar a reprodução pelo notch; o Mochi dança enquanto toca.
- 🎧 **Pílula do Spotify** *(macOS, build do GitHub)* — adicione a pílula do Spotify em Ajustes → Pílulas ativas: capa do álbum, título e artista, uma barra de progresso que você arrasta para avançar, tocar/pausar, anterior/próxima, aleatório, repetir e volume, direto do notch; o Mochi dança enquanto toca.
- 🎧 **Pílula do Yandex Music** *(macOS, build do GitHub; Windows)* — adicione a pílula do Yandex Music em Ajustes → Pílulas ativas: título e artista, uma barra de progresso que você arrasta para avançar, tocar/pausar e anterior/próxima, direto do notch; o Mochi dança enquanto toca. No Mac ela lê o "Tocando agora" do sistema — sem permissão, sem conta, mas sem capa nem volume; no Windows usa os controles de mídia, com a capa e o volume do mixer.
- 👗 **Vista o Mochi** — clique com o botão direito nele para abrir o guarda-roupa. Ele também se veste para as estações do ano sozinho.
- ⌨️ **Atalhos de teclado** — abra o chat, vá para um alerta ou um terminal, troque de pílula, silencie, mande o Mochi para a área de trabalho ou abra o guarda-roupa de qualquer lugar; tudo personalizável em Ajustes → Atalhos.
- 🎭 **Um personagem de verdade** — respiração em repouso, piscadas, olhos numa esfera que seguem o mouse, expressões, 28 sons feitos à mão, uma saudação ao abrir.
- 🔊 **Seus próprios sons** *(macOS)* — coloque um arquivo com o nome de um dos sons do Mochi (`finish.wav`, `approval.mp3`…) em Ajustes → Geral → Som → **Abrir pasta de sons** para substituí-lo.
- 🗣️ **« OK Coucou »** *(macOS, build do GitHub)* — fale com o Mochi como se fosse o Jarvis. Diga « OK Coucou » e pergunte: « quanto eu faturei no Stripe hoje? », « troque o GitHub pelo Stripe », « toque um Daft Punk », « quem ganhou o jogo ontem à noite? », « mande um e-mail para o Enzo dizendo que a imagem está pronta ». O Claude é o cérebro (sua própria chave de API da Anthropic, definida em Ajustes → Chat); o reconhecimento de voz roda no seu Mac, e só suas palavras e os dados que o Coucou lê para responder vão para a Anthropic, nunca o áudio. O Mochi escuta, pensa e responde em voz alta; e-mails abrem no notch e só saem quando você clica em Enviar. Ajustes → Voz.
- 🎙️ **Dite no chat** *(macOS, build do GitHub)* — clique no microfone ao lado do campo do chat e fale em qualquer um dos seus idiomas (o Coucou detecta o que você falou, ou clique com o botão direito no microfone para escolher); o reconhecimento de voz roda no seu Mac quando ele suporta.
- ↘️ **O notch ou um canto** *(macOS, build do GitHub)* — coloque o Coucou em qualquer canto da tela: arraste o Mochi até lá, ou Ajustes → Geral → Tela → Posição. Um pequeno bloco com o Mochi em repouso; aberto, as outras pílulas ficam num quarto de círculo ao redor dele.
- 🔎 **Pesquise nos ajustes** — digite na barra lateral da janela do Coucou para encontrar qualquer ajuste *(build do GitHub no macOS, Windows, Linux)*.
- 🫥 **Invisível quando ocioso** — se esconde quando nada está rodando, dá uma espiada quando você passa o mouse no notch (a borda de cima da tela no Windows e no Linux).
- 🖥️ **Qualquer Mac, com ou sem notch** — num iMac, num Mac mini ou num MacBook com a tampa fechada num monitor externo, o Mochi fica numa barrinha no topo da tela. Com vários monitores, escolha a tela dele em Ajustes → Geral, ou deixe-o seguir o mouse *(macOS)*.
- 📱 **Coucou no iPhone** — suas sessões, aprovações e serviços no bolso, com Live Activities, widgets e Siri. Veja [Coucou no iPhone](#coucou-no-iphone).
- 🤖 **Coucou para Android** — seus agentes, aprovações com sua digital, perguntas, chat e widgets na tela inicial de um celular Android, conectado ao Coucou no seu Mac *(build do GitHub)*, no Windows ou no Linux pelo seu Wi-Fi. Por [@Rhytam23](https://github.com/Rhytam23). Veja [Coucou para Android](#coucou-para-android).
- 📅 **Resumo semanal** *(macOS)* — toda segunda-feira de manhã o Coucou mostra um resumo da semana anterior: tempo programando, sessões, arquivos, linhas alteradas, comandos, permissões, agente e projeto principais, dia mais movimentado e sessão mais longa. Compartilhe como uma imagem 1080 × 1920 com o Mochi — nomes de projetos opcionais. Tudo local, sem sincronização.
- 🌍 **16 idiomas** — English, 简体中文, 繁體中文, हिन्दी, Español, العربية, Français, বাংলা, Português, Русский, Bahasa Indonesia, Deutsch, Türkçe, ไทย, 한국어, 日本語. Escolha um em Ajustes → Geral → Idioma; chinês tradicional e tailandês estão só no Mac por enquanto. Traduções da comunidade são bem-vindas.
- 🔒 **Privado por concepção** — sem telemetria, sem conta. As chaves ficam no Keychain do macOS, no Gerenciador de Credenciais do Windows ou no Secret Service do Linux (GNOME Keyring, KWallet). O app só fala com os serviços que você conecta (e, se você concordar, com a API de releases do GitHub para avisar sobre novas versões).

## Coucou no iPhone

O app do Mac faz o trabalho; o app do iPhone mantém você informado quando você se afasta. Ele vai tão fundo no ecossistema Apple quanto uma ferramenta de desenvolvimento pode ir:

<table>
<tr>
<td colspan="3" align="center"><img src="docs/media/iphone-live-activity.jpg" width="520" alt="O Mochi na Tela Bloqueada, esperando seu OK com Negar e Permitir"></td>
</tr>
<tr>
<td width="33%"><img src="docs/media/iphone-approval.jpg" alt="Um pedido de permissão no iPhone, Permitir com Face ID"></td>
<td width="33%"><img src="docs/media/iphone-session.jpg" alt="Uma sessão do Claude Code no iPhone: o prompt, o que ela fez, a resposta do Claude e a próxima instrução"></td>
<td width="33%"><img src="docs/media/iphone-widgets.jpg" alt="Widgets da Tela de Início com o Mochi de cada agente e serviço"></td>
</tr>
</table>

- 🏝️ **Live Activity e Dynamic Island** — bloqueie o Mac enquanto um agente trabalha e o Mochi vai para a Tela Bloqueada e a Dynamic Island do iPhone com o estado do agente, depois volta ao notch quando você desbloqueia. **Permita** ou **Negue** uma permissão direto da Tela Bloqueada, sem abrir o app.
- 🔔 **Notificações com ações** — Permitir, Revisar ou Negar uma permissão, escolher uma resposta para a pergunta do Claude ou responder a um agente que terminou, direto da notificação.
- 🔐 **Face ID em cada Permitir** — nada roda no seu Mac sem o seu toque explícito; o Mac só aplica uma decisão feita para o pedido exato que ele está esperando.
- 💬 **Fale com seus agentes** — acompanhe cada sessão ao vivo (passos, diffs, o último turno), responda perguntas e envie a próxima instrução para o Mac por texto ou voz.
- 🧩 **Widgets, Central de Controle, Siri e Atalhos** — widgets da Tela de Início e da Tela Bloqueada, um controle na Central de Controle, pergunte à Siri como estão seus agentes ou envie uma instrução ao Claude, na Siri e nos Atalhos.
- 🔎 **Spotlight e Foco** — encontre turnos antigos no Spotlight; um filtro de Foco mostra só os agentes esperando por você.
- 📊 **Seus serviços de perto** — GitHub, Vercel, Stripe, Cal.com, n8n, Notion, Resend: o Mac lê as APIs deles com as chaves do Keychain e o iPhone mostra os números e as listas. Ações seguras (rodar o CI de novo, refazer o deploy, fazer merge de um PR, pausar um workflow) protegidas por Face ID; nada que movimente dinheiro ou envie e-mail.
- 🫧 **Liquid Glass, nativo até o osso** — SwiftUI, abas, transições de zoom, menus de contexto, ações de deslizar, ícones alternativos, Mochi a 120 Hz.
- 🔒 **Pelo seu próprio iCloud** — as sessões sincronizam pelo seu banco de dados privado do CloudKit; nomes de projetos, comandos e perguntas são criptografados com suas chaves do iCloud. Nenhum servidor do Coucou vê seus projetos, comandos ou chaves. Ative no app do Mac: Ajustes → Geral → iPhone.

**Tenha no seu iPhone em 3 passos:** instale o Coucou no iPhone ([Entre no beta do TestFlight](https://testflight.apple.com/join/3GpeHv2b) — grátis, App Store em breve), ative **Ajustes → Geral → iPhone** no app do Mac (0.1.9 ou posterior) e use a mesma Conta Apple no iCloud nos dois. Guia completo, solução de problemas e como compilar você mesmo: [docs/IPHONE.md](docs/IPHONE.md).

> 📱 Quer o Mochi nas *costas* do seu iPhone também? É o [Botan](https://louisraille.fr/botan): a lista de fundadores está aberta.

## Coucou para Android

O **Coucou para Android** leva o Mochi para celulares Android. Foi criado por [Rhytam Biswas (@Rhytam23)](https://github.com/Rhytam23) e fica em [`android/`](android/).

- 🔐 **Aprove pelo celular** — um pedido de permissão aparece sobre qualquer tela, até com o celular bloqueado; **Permitir** exige sua digital ou o bloqueio de tela, **Negar** não. Um comando longo demais para ser mostrado inteiro só pode ser permitido no computador.
- 🧑‍💻 **Seus agentes num relance** — o agente que precisa de você, os outros abaixo, o uso do plano e seus serviços quando o computador os compartilha.
- 💬 **Respostas e chat** — responda às perguntas do Claude Code e converse pelas chaves de IA do próprio computador (as chaves nunca saem do computador).
- 🏝️ **Uma ilha sobre os outros apps** *(opcional)* — uma ilha preta desce do recorte da câmera enquanto um agente trabalha, além de um bloco nas configurações rápidas e uma notificação contínua.
- 🧩 **Widgets na tela inicial** — nove deles, de um Mochi minúsculo a um cartão grande com uso do plano e botões rápidos. Laranja quando algo espera por você, azul enquanto trabalha, verde quando termina. Somente leitura: um pedido é sempre decidido no app.
- 🔒 **Local e privado** — o celular fala direto com o seu computador pelo Wi-Fi, pareado com um QR code e um certificado fixado. A conexão com o celular vem **desligada por padrão**, e nada fica escutando até você ligá-la.

**Status:** testado num celular de verdade (Android 13) com o app do Windows. A conexão com o celular está no **Coucou 0.4.0 para Windows e Linux**; iniciar uma sessão do Claude Code pelo celular exige o **Coucou 0.6.0 para Windows ou Linux**. Baixe o APK assinado na [última release do Android](https://github.com/Louis-CFM/coucou/releases/tag/android-v0.6.0). O Android precisa do Coucou no **Windows ou Linux**, ou do Coucou 0.6.0 ou posterior no **Mac** (build do GitHub), Android 11 ou posterior, e os dois na mesma rede Wi-Fi. Guia completo: [`android/README.md`](android/README.md).

<table>
<tr>
<td><img src="docs/media/claude-code.png" alt="Sessão do Claude Code"></td>
<td><img src="docs/media/stripe.png" alt="Pagamentos do Stripe"></td>
</tr>
<tr>
<td><img src="docs/media/chat.png" alt="Chat com o Claude"></td>
<td><img src="docs/media/dizzy.png" alt="Cutucadas demais"></td>
</tr>
</table>

## Versões

As versões do macOS são publicadas com tags `v*`. Veja o [CHANGELOG.md](CHANGELOG.md) para as notas completas de cada versão.

| Versão | Data | Destaques |
|---------|------|------------|
| [0.11.0](https://github.com/Louis-CFM/coucou/releases/tag/v0.11.0) | 29 dez 2026 | AirDrop, Mensagens e Compartilhar pelo notch, vários arquivos de uma vez; as respostas do iPhone chegam mais rápido ao Mac; chat, tarefas e memória pelo celular Android; Yandex Music; um resumo do Telegram e do WhatsApp mais claro |
| [0.10.0](https://github.com/Louis-CFM/coucou/releases/tag/v0.10.0) | 4 dez 2026 | Equipes de Mochis com um líder; Mochis no Telegram e no WhatsApp; PR Triage; crie seu próprio Mochi em 4 passos; Mochis da comunidade; a Memória guarda suas cópias e capturas de tela |
| [0.9.1](https://github.com/Louis-CFM/coucou/releases/tag/v0.9.1) | 1 dez 2026 | Todos os Mochis prontos na nuvem menos o Memory Gardener: triagem, correções noturnas, CI, dependências, releases, Ship Log, Prod Watch; as mudanças voltam como PR em rascunho com o seu clique |
| [0.9.0](https://github.com/Louis-CFM/coucou/releases/tag/v0.9.0) | 1 dez 2026 | Uma nova primeira abertura com o Mochi no notch; Coucou Cloud, Mochis que revisam seus PRs enquanto o Mac dorme (US$ 9/mês, sua chave da Anthropic); Planos; Ajustes num só lugar |
| [0.8.0](https://github.com/Louis-CFM/coucou/releases/tag/v0.8.0) | 29 nov 2026 | Mochis prontos: nove agentes para seus repositórios (correções noturnas, revisão de PRs, CI, triagem, monitoramento de produção), cada um com sua roupa; nada é enviado ou publicado sem o seu clique |
| [0.7.0](https://github.com/Louis-CFM/coucou/releases/tag/v0.7.0) | 29 nov 2026 | Memória e Mochis: o Coucou lembra das suas sessões e conversas com o Claude, e pequenos agentes trabalham a partir disso (um resumo matinal, rascunhos de resposta aos seus e-mails) |
| [0.6.2](https://github.com/Louis-CFM/coucou/releases/tag/v0.6.2) | 24 nov 2026 | O quarto do Mochi: uma página da janela do Coucou onde o Mochi, o clima do seu CI e suas ferramentas ficam ao vivo num quartinho, com as aprovações na porta |
| [0.6.1](https://github.com/Louis-CFM/coucou/releases/tag/v0.6.1) | 19 nov 2026 | Mochi mais leve em Macs de 120 Hz (60 fps aberto, 30 recolhido), lista de fundadores do Botan, correções de travamento na permissão de fala e no Flow no macOS 27 |
| [0.6.0](https://github.com/Louis-CFM/coucou/releases/tag/v0.6.0) | 12 nov 2026 | Inicie uma sessão do Claude Code pelo notch, solte um arquivo numa sessão, captura ⌘⇧2 copiada, aprove comandos do Antigravity, conexão com celular Android, Coucoudoro |
| [0.5.8](https://github.com/Louis-CFM/coucou/releases/tag/v0.5.8) | 31 out 2026 | Correções de @Ohualtex: aprovações e perguntas ficam no lugar, o Mochi da área de trabalho continua visível, arquivos soltos não se sobrescrevem mais |
| [0.5.7](https://github.com/Louis-CFM/coucou/releases/tag/v0.5.7) | 31 out 2026 | E-mail no notch: pesquisa, filtros, leitura, organização automática com regras e Desfazer, planos de e-mail pelo chat; pesquisa nos ajustes; o Coucou num canto da tela |
| [0.5.6](https://github.com/Louis-CFM/coucou/releases/tag/v0.5.6) | 30 out 2026 | Chat na sua própria assinatura de IA (Claude Code, Antigravity, Gemini CLI, Codex, Cursor, Copilot), ativado em Ajustes → Chat; coreano e japonês |
| [0.5.5](https://github.com/Louis-CFM/coucou/releases/tag/v0.5.5) | 29 out 2026 | Chat no seu plano Claude sem chave de API; cada sessão separada atrás da sua pílula, perguntas lado a lado; Claude Code numa máquina remota |
| [0.5.4](https://github.com/Louis-CFM/coucou/releases/tag/v0.5.4) | 29 out 2026 | Confiabilidade: 25 correções da comunidade — o servidor de hooks nunca desiste, seus próprios hooks ficam intactos, sem travar sem microfone, pílulas do n8n, Stripe e GitHub mais fiéis |
| [0.5.3](https://github.com/Louis-CFM/coucou/releases/tag/v0.5.3) | 22 out 2026 | O Mochi fica azul quando uma nova versão espera; Novidades e o seu Coucou até agora após cada atualização; Pague um café para o Mochi |
| [0.5.2](https://github.com/Louis-CFM/coucou/releases/tag/v0.5.2) | 20 out 2026 | Nova versão no notch, um clique para instalar; alemão, turco, tailandês, chinês tradicional; Homebrew; aprovação de planos pelo notch |
| [0.5.1](https://github.com/Louis-CFM/coucou/releases/tag/v0.5.1) | 18 out 2026 | WhatsApp num clique: o Coucou instala e inicia o gateway, sem Terminal |
| [0.5.0](https://github.com/Louis-CFM/coucou/releases/tag/v0.5.0) | 18 out 2026 | WhatsApp no notch (experimental), o Mochi sente o seu Mac, uma captura de tela para o Claude, ditado que escreve prompts ou traduz |
| [0.4.0](https://github.com/Louis-CFM/coucou/releases/tag/v0.4.0) | 14 out 2026 | O Coucou vira um app: ditado do Flow em qualquer lugar, Parakeet offline, o Notetaker, uma janela no Dock |
| [0.3.0](https://github.com/Louis-CFM/coucou/releases/tag/v0.3.0) | 11 out 2026 | « OK Coucou »: fale com o Mochi, com o Claude por trás — pílulas, música, seus serviços, busca na web, e-mails |
| [0.2.3](https://github.com/Louis-CFM/coucou/releases/tag/v0.2.3) | 8 out 2026 | Sessões de terminal, Spotify, uma cor por Mochi, ditado em qualquer idioma, abrir ao passar o mouse, seus próprios sons |
| [0.2.2](https://github.com/Louis-CFM/coucou/releases/tag/v0.2.2) | 8 out 2026 | Escolha a tela do Mochi, pílula do Claude Desktop, uso do plano Codex, perguntas completas, settings.json mais seguro |
| [0.2.1](https://github.com/Louis-CFM/coucou/releases/tag/v0.2.1) | 7 out 2026 | Suporte ao Hermes Agent |
| [0.2.0](https://github.com/Louis-CFM/coucou/releases/tag/v0.2.0) | 6 out 2026 | Copilot CLI, Muse Code, OpenCode e Amp, resumo semanal, 10 idiomas |
| [0.1.9](https://github.com/Louis-CFM/coucou/releases/tag/v0.1.9) | 6 out 2026 | Serviços no iPhone com detalhes e ações ao vivo, Live Activity mais esperta |
| [0.1.8](https://github.com/Louis-CFM/coucou/releases/tag/v0.1.8) | 5 out 2026 | Coucou no iPhone: sessões, widgets, aprovações com Face ID, o Mochi na Dynamic Island |
| [0.1.7](https://github.com/Louis-CFM/coucou/releases/tag/v0.1.7) | 4 out 2026 | Atalhos de teclado |
| [0.1.6](https://github.com/Louis-CFM/coucou/releases/tag/v0.1.6) | 4 out 2026 | Mochi na área de trabalho |
| [0.1.5](https://github.com/Louis-CFM/coucou/releases/tag/v0.1.5) | 4 out 2026 | Guarda-roupa e roupas das estações, nova saudação ao abrir |
| [0.1.4](https://github.com/Louis-CFM/coucou/releases/tag/v0.1.4) | 3 out 2026 | Diffs ao vivo, pull requests do GitHub, CI, revisões e grade de contribuições |
| [0.1.3](https://github.com/Louis-CFM/coucou/releases/tag/v0.1.3) | 3 out 2026 | Responda às perguntas do Claude pelo notch, uso do plano, modelos locais, Apple Music |
| [0.1.2](https://github.com/Louis-CFM/coucou/releases/tag/v0.1.2) | 2 out 2026 | Suporte a Codex e Cursor, o cartão de permissão fica até você responder |
| [0.1.1](https://github.com/Louis-CFM/coucou/releases/tag/v0.1.1) | 2 out 2026 | Chat com Gemini e OpenAI, build para Linux, mais agentes e pílulas, reforço de segurança |
| [0.1.0](https://github.com/Louis-CFM/coucou/releases/tag/v0.1.0) | 27 set 2026 | Primeira versão: Mochi, sessões do Claude Code, chat, soltar arquivos, integrações |

Windows e Linux são lançados juntos, com as tags `windows-v*` e `linux-v*`. O instalador mais novo do Windows está sempre em [`windows-latest`](https://github.com/Louis-CFM/coucou/releases/tag/windows-latest), e o AppImage mais novo do Linux em [`linux-latest`](https://github.com/Louis-CFM/coucou/releases/tag/linux-latest).

| Windows e Linux | Data | Destaques |
|---------|------|------------|
| 0.8.6 · [Linux](https://github.com/borges-tecnologias/coucou-linux-fork/releases/tag/v0.8.6) | 30 dez 2026 | As novidades de PC da 0.11.0 do desenvolvedor: o Botan no iPhone pareado com o PC (aprovações com Face ID e respostas pelo celular, direto pelo Wi-Fi), mais pelo celular Android (enviar uma skin, iniciar tarefas com Codex, Cursor Agent ou Antigravity, pesquisar na Memória), "Fora do Wi-Fi de casa" sempre visível em Ajustes → Celular Android |
| 0.8.5 · [Linux](https://github.com/borges-tecnologias/coucou-linux-fork/releases/tag/v0.8.5) (correções para Ubuntu 26.04) | 30 dez 2026 | Atualização com um clique a partir deste fork (Ajustes → Atualizações e uma faixa na janela), tamanho da ilha (5 tamanhos ou uma alça para arrastar), transparência e posição, uma pílula do Flow que pode ser movida, sem bloco preto na abertura, sem mais congelar a área de trabalho com NVIDIA (o renderizador DMA-BUF do WebKit vazava fences da GPU), atalhos globais e o segurar-para-falar do Flow no GNOME Wayland (`fr.louisraille.coucou.desktop` para o portal), o npm install do brain a partir do AppImage, Spotify aberto com o seu próprio ambiente |
| 0.8.4 · [Windows](https://github.com/Louis-CFM/coucou/releases/tag/windows-v0.8.4) · [Linux](https://github.com/Louis-CFM/coucou/releases/tag/linux-v0.8.4) | 15 dez 2026 | A memória não gasta mais seu limite do Claude sem pedir, Conectar o Claude Code no Windows, um Grafo legível |
| 0.8.3 · [Windows](https://github.com/Louis-CFM/coucou/releases/tag/windows-v0.8.3) · [Linux](https://github.com/Louis-CFM/coucou/releases/tag/linux-v0.8.3) | 10 dez 2026 | O Grafo aparece em qualquer placa de vídeo, profundidade de leitura da Memória, Conectar o Claude Code corrigido |
| 0.8.2 · [Windows](https://github.com/Louis-CFM/coucou/releases/tag/windows-v0.8.2) · [Linux](https://github.com/Louis-CFM/coucou/releases/tag/linux-v0.8.2) | 10 dez 2026 | Ajustes › Celular organizado como no Mac |
| 0.8.1 · [Windows](https://github.com/Louis-CFM/coucou/releases/tag/windows-v0.8.1) · [Linux](https://github.com/Louis-CFM/coucou/releases/tag/linux-v0.8.1) | 10 dez 2026 | Memória › Grafo, sua memória como uma galáxia, e Memória › Cópias, o que você copia sempre à mão |
| 0.8.0 · [Windows](https://github.com/Louis-CFM/coucou/releases/tag/windows-v0.8.0) · [Linux](https://github.com/Louis-CFM/coucou/releases/tag/linux-v0.8.0) | 10 dez 2026 | A janela do Coucou organizada como no Mac, Memória (pesquise tudo o que você fez com Claude, Codex, Gemini, ChatGPT…), sua memória conectada a todas as IAs, os Mochis e sua nuvem, os planos, a pílula do Yandex Music no Windows |
| 0.7.0 · [Windows](https://github.com/Louis-CFM/coucou/releases/tag/windows-v0.7.0) · [Linux](https://github.com/Louis-CFM/coucou/releases/tag/linux-v0.7.0) | 4 dez 2026 | O quarto do Mochi, o Guarda-roupa com 26 skins, nove roupas novas, a ilha no GNOME, Zed no Hyprland, um clique na pílula abre a janela do agente, uma janela que não ocupa mais um núcleo da CPU |
| 0.6.0 · [Windows](https://github.com/Louis-CFM/coucou/releases/tag/windows-v0.6.0) · [Linux](https://github.com/Louis-CFM/coucou/releases/tag/linux-v0.6.0) | 21 nov 2026 | Inicie uma sessão do Claude Code pela ilha ou pelo celular Android, solte um arquivo numa sessão, aprove Antigravity e OpenCode, lista de fundadores do Botan |
| 0.5.9 · [Windows](https://github.com/Louis-CFM/coucou/releases/tag/windows-v0.5.9) · [Linux](https://github.com/Louis-CFM/coucou/releases/tag/linux-v0.5.9) | 3 nov 2026 | A ilha nunca some (o Mochi ou a hora quando fechada), ✕ para recolhê-la, o ditado mantém seu idioma, sua própria tecla de ditado, silêncio enquanto você fala |
| 0.5.8 · [Windows](https://github.com/Louis-CFM/coucou/releases/tag/windows-v0.5.8) · [Linux](https://github.com/Louis-CFM/coucou/releases/tag/linux-v0.5.8) | 31 out 2026 | 14 correções e recursos de @Ohualtex: fila de pedidos de permissão, cartões e pílula do Claude Desktop, uso do plano na ilha compacta, pílula do Flow num canto |
| 0.5.7 · [Windows](https://github.com/Louis-CFM/coucou/releases/tag/windows-v0.5.7) · [Linux](https://github.com/Louis-CFM/coucou/releases/tag/linux-v0.5.7) | 31 out 2026 | E-mail com o Outlook clássico no Windows: pesquisa, filtros, organização automática, planos de e-mail pelo chat; pesquisa nos ajustes |
| 0.5.6 · [Windows](https://github.com/Louis-CFM/coucou/releases/tag/windows-v0.5.6) · [Linux](https://github.com/Louis-CFM/coucou/releases/tag/linux-v0.5.6) | 30 out 2026 | Chat na sua própria assinatura de IA (Claude Code, Antigravity, Gemini CLI, Codex, Cursor, Copilot); coreano e japonês |
| 0.5.5 · [Windows](https://github.com/Louis-CFM/coucou/releases/tag/windows-v0.5.5) · [Linux](https://github.com/Louis-CFM/coucou/releases/tag/linux-v0.5.5) | 29 out 2026 | Sem chave de API? Seu próprio Claude Code responde o chat, a revisão do Flow e as notas de uma chamada, no seu plano Claude |
| 0.5.4 · [Windows](https://github.com/Louis-CFM/coucou/releases/tag/windows-v0.5.4) · [Linux](https://github.com/Louis-CFM/coucou/releases/tag/linux-v0.5.4) | 29 out 2026 | Confiabilidade: 25 correções da comunidade — o servidor de hooks nunca desiste, os cartões de aprovação somem quando o terminal assume, uma pílula do Flow mais robusta, nomes de grupos do WhatsApp |
| 0.5.3 · [Windows](https://github.com/Louis-CFM/coucou/releases/tag/windows-v0.5.3) · [Linux](https://github.com/Louis-CFM/coucou/releases/tag/linux-v0.5.3) | 22 out 2026 | WhatsApp na ilha (experimental): instalação do gateway num clique, suas conversas e respostas |
| 0.5.2 · [Windows](https://github.com/Louis-CFM/coucou/releases/tag/windows-v0.5.2) · [Linux](https://github.com/Louis-CFM/coucou/releases/tag/linux-v0.5.2) | 22 out 2026 | O Mochi fica azul quando uma nova versão espera, Novidades após cada atualização; pílulas do GitLab e do Gitea; o resumo semanal no Android |
| 0.5.1 · [Windows](https://github.com/Louis-CFM/coucou/releases/tag/windows-v0.5.1) · [Linux](https://github.com/Louis-CFM/coucou/releases/tag/linux-v0.5.1) | 20 out 2026 | Nova versão na ilha, um clique para instalar no Windows; alemão e turco; um relógio opcional; uso de CPU ocioso no Linux corrigido |
| 0.5.0 · [Windows](https://github.com/Louis-CFM/coucou/releases/tag/windows-v0.5.0) · [Linux](https://github.com/Louis-CFM/coucou/releases/tag/linux-v0.5.0) | 15 out 2026 | Alcança o Mac: a janela do Coucou, ditado do Flow com Parakeet offline (X11 e Wayland), o Notetaker, « OK Coucou » |
| 0.4.0 · [Windows](https://github.com/Louis-CFM/coucou/releases/tag/windows-v0.4.0) · [Linux](https://github.com/Louis-CFM/coucou/releases/tag/linux-v0.4.0) | 11 out 2026 | Seu celular Android: a conexão para o Coucou para Android, por @Rhytam23 — aprovações com sua digital, respostas, chat, desligado por padrão |
| 0.3.0 · [Windows](https://github.com/Louis-CFM/coucou/releases/tag/windows-v0.3.0) · [Linux](https://github.com/Louis-CFM/coucou/releases/tag/linux-v0.3.0) | 9 out 2026 | O Linux alcança: Spotify com o Mochi dançando, atalhos globais no Wayland, Abrir terminal traz o terminal de volta; abrir ao passar o mouse, seus próprios sons, uma cor por Mochi |
| 0.2.0 · [Windows](https://github.com/Louis-CFM/coucou/releases/tag/windows-v0.2.0) | 8 out 2026 | Alcança o Mac: nove agentes com aprovações, chat com qualquer IA, uso do plano, GitHub, guarda-roupa, 10 idiomas |
| 0.1.1 · [Linux](https://github.com/Louis-CFM/coucou/releases/tag/linux-v0.1.1) | 1 out 2026 | Primeiro build para Linux (beta) |

O Coucou para Android, por [@Rhytam23](https://github.com/Rhytam23), é lançado com as tags `android-v*`.

| Android | Data | Destaques |
|---------|------|------------|
| [0.7.2](https://github.com/Louis-CFM/coucou/releases/tag/android-v0.7.2) | 27 dez 2026 | O resumo do ano espera até o celular ter contado 3 dias do ano |
| [0.7.1](https://github.com/Louis-CFM/coucou/releases/tag/android-v0.7.1) | 27 dez 2026 | O resumo do ano vira uma história: slides animados em tela cheia com o Mochi, claro e escuro, e uma imagem para compartilhar |
| 0.7.0 (não lançada) | – | Permitir rodar em segundo plano com um toque para os pedidos chegarem ao celular bloqueado, 26 skins no guarda-roupa do Mochi, as nove roupas novas, um Mochi mais leve em telas de 120 Hz, deploy do relay com um clique, um tema de inverno, um resumo do ano, o quarto do Mochi, escolha do agente numa nova tarefa e busca na memória (essas duas precisam do app do Windows atualizado), hora da festa |
| [0.6.0](https://github.com/Louis-CFM/coucou/releases/tag/android-v0.6.0) | 21 nov 2026 | Inicie uma sessão do Claude Code no seu computador Windows ou Linux pelo celular (desligado por padrão, modo de permissão padrão), alertas falados quando um agente precisa de você ou termina |
| [0.5.0](https://github.com/Louis-CFM/coucou/releases/tag/android-v0.5.0) | 13 nov 2026 | Deslize a ilha para cima para guardá-la, nada se perde com o deslize (notificações silenciosas), esconda a ilha no Não Perturbe, mais seis idiomas (16 traduções), uma conexão via relay mais estável para testadores |
| [0.4.0](https://github.com/Louis-CFM/coucou/releases/tag/android-v0.4.0) | 3 nov 2026 | Funciona com um Mac, assim como com Windows e Linux; a ilha volta ao centro numa resolução de tela menor |
| [0.3.0](https://github.com/Louis-CFM/coucou/releases/tag/android-v0.3.0) | 22 out 2026 | Um tema claro e as cores do seu celular, mais nove idiomas (árabe da direita para a esquerda), ações rápidas, um widget de Equipe, Compartilhar com o Coucou, o resumo semanal, silenciar por agente |
| [0.2.0](https://github.com/Louis-CFM/coucou/releases/tag/android-v0.2.0) | 13 out 2026 | Nove widgets na tela inicial: o Mochi, seus agentes, uso do plano e botões rápidos, coloridos pelo estado |
| [0.1.0](https://github.com/Louis-CFM/coucou/releases/tag/android-v0.1.0) | 11 out 2026 | Primeira versão: seus agentes, aprovações com sua digital, respostas e chat, conectado ao Windows ou ao Linux |

## Modo demonstração

Sem chave de API, sem Claude Code, sem configuração — abra **Ajustes → Geral → Demonstração**, clique em **Experimentar o modo demonstração** e o Coucou percorre uma sessão roteirizada: uma sessão do Claude Code com passos ao vivo e um diff que você pode ler, um pedido de permissão, um AskUserQuestion, uma sessão paralela do Codex, as pílulas do GitHub, Stripe, Vercel e outras integrações com dados de exemplo, o chat com uma resposta em streaming, o resumo semanal com uma imagem de compartilhamento que você pode salvar de verdade.

Nada é gravado em disco durante a demonstração — nenhuma entrada no Keychain, nenhum arquivo de hook, nenhum histórico de resumos. Suas sessões e chaves reais são guardadas e restauradas exatamente como estavam quando você para.

## Instalação

### App Store

O Coucou está chegando à **Mac App Store** e à **App Store do iPhone**: um clique para instalar, atualizações automáticas, e o app do iPhone se pareia com o Mac pela sua conta do iCloud, sem nada para configurar. Os links estarão aqui assim que a Apple os publicar.

O build da App Store do app do Mac roda na sandbox da Apple, então alguns recursos ficam no build do GitHub: agentes além do Claude Code, Cursor e Claude Desktop (Codex, Gemini CLI, Antigravity, Copilot CLI…), uso dos planos Claude e Codex, o chat pela sua assinatura de IA, a janela do Coucou (ditado do Flow, o Notetaker, a pesquisa nos ajustes), « OK Coucou », E-mail, WhatsApp, Apple Music, Spotify, Yandex Music, a pílula de Portfólio, captura de tela, anexar a janela da frente ao chat, e atualizações de dentro do app (a App Store o atualiza).

### iPhone

1. **Instale o Coucou no iPhone** (iOS 18 ou posterior): instale o [TestFlight](https://apps.apple.com/app/testflight/id899247664) pela App Store, depois [Entre no beta do TestFlight](https://testflight.apple.com/join/3GpeHv2b). O beta é grátis; a Apple o limita a 10.000 testadores. A versão da App Store chega em breve.
   *A Apple está revisando o beta: ele abre em um ou dois dias — se o link ainda não estiver aceitando testadores, volte em breve.*
2. **No Mac**, com o Coucou 0.1.9 ou posterior: **Ajustes… → Geral → iPhone**, ative **Mostrar minhas sessões de agentes no meu iPhone** e **Mover o Mochi para a Dynamic Island do iPhone quando o Mac estiver bloqueado** para a Tela Bloqueada.
3. **A mesma Conta Apple** no iCloud no Mac e no iPhone. Essa é toda a conexão: sem conta, sem código de pareamento.
4. Abra o Coucou no iPhone, permita as notificações e inicie uma sessão do Claude Code no Mac.

Todo o resto, incluindo a solução de problemas, está em [docs/IPHONE.md](docs/IPHONE.md).

### Android

1. **Baixe** o `Coucou-Android-0.6.0.apk` da [página da release](https://github.com/Louis-CFM/coucou/releases/tag/android-v0.6.0) no seu celular (Android 11 ou posterior) e abra-o. O Android pede uma vez para permitir instalações pelo navegador ou pelo gerenciador de arquivos. Você também pode [compilar a partir do código-fonte](#compilar-a-partir-do-código-fonte).
2. **No computador**, instale o Coucou **0.4.0 ou posterior** para [Windows](#windows) ou [Linux](#linux): **Ajustes → Celular Android**, ative **Conexão com o celular**. Se o Windows perguntar sobre o firewall, permita o Coucou em redes privadas.
3. **Mostrar código de pareamento** e escaneie-o com o app. O celular e o computador precisam estar na mesma rede Wi-Fi.

Todo o resto, incluindo a solução de problemas, está em [`android/README.md`](android/README.md).

### Homebrew (macOS)

```bash
brew tap louis-cfm/coucou https://github.com/Louis-CFM/coucou
brew install --cask coucou
```

Ele instala o mesmo build do GitHub, assinado e notarizado, do download abaixo. Depois o Coucou se atualiza sozinho pelo notch; `brew upgrade --cask --greedy coucou` também funciona.

### Download para macOS

1. Baixe o `Coucou.zip` mais recente em [Releases](https://github.com/Louis-CFM/coucou/releases).
2. Descompacte e mova o **Coucou.app** para `/Applications`.
3. Abra-o e clique em **Abrir** quando o macOS pedir confirmação. Atualizando a partir da 0.1.0? O macOS pode pedir, uma vez para cada chave que você salvou, que o Coucou possa usá-la: digite a senha do Mac e clique em **Sempre Permitir**.

### Windows

Baixe o **[Coucou-Windows.msi](https://github.com/Louis-CFM/coucou/releases/download/windows-latest/Coucou-Windows.msi)** ou o **[Coucou-Windows-setup.exe](https://github.com/Louis-CFM/coucou/releases/download/windows-latest/Coucou-Windows-setup.exe)** (Windows 10/11, sempre a versão mais nova) e execute-o. Você também pode [compilar a partir do código-fonte](#compilar-a-partir-do-código-fonte).

**O Windows vai mostrar um aviso na primeira vez — isso é esperado.** O instalador ainda não tem assinatura de código, então o SmartScreen não conhece o editor:

1. Aparece uma tela **"O Windows protegeu o computador"**, com *Editor: Editor desconhecido*.
2. Clique em **Mais informações**. Isso mostra um botão **Executar assim mesmo**.
3. Clique em **Executar assim mesmo**. O instalador começa normalmente.

Isso acontece só porque o app ainda não é assinado com um certificado pago. O Coucou é open source, e o Microsoft Defender verifica o instalador como limpo.

O **Windows e Linux 0.8.1** adicionam o **Grafo** da memória (uma galáxia ao seu redor) e as **Cópias**. O **Windows e Linux 0.8.0** organizam a janela do Coucou como no Mac e trazem a **Memória** (pesquise tudo o que você fez com Claude Code, Codex, Gemini, ChatGPT e os outros, conectada de volta a cada um deles em Memória › Fontes), **os Mochis** com sua nuvem, e os **Planos**; o Coucou instala o coucou-brain para você. O **Windows e Linux 0.7.0** trazem o quarto do Mochi, o Guarda-roupa (26 skins, e as suas próprias), nove roupas novas, a ilha sob o painel superior do GNOME, Zed no Hyprland e uma janela que não ocupa mais um núcleo da CPU. A **0.6.0** inicia uma sessão do Claude Code pela ilha (escolha um projeto, diga o que fazer) ou pelo [Coucou para Android](#coucou-para-android) 0.6.0, solta um arquivo numa sessão para pôr seu caminho no prompt, e aprova Antigravity e OpenCode pela ilha. A **0.5.9** mantém uma pequena ilha no topo da tela depois de fechada (com o Mochi, a hora ou o seu uso do Claude), recolhe-a com ✕, mantém seu idioma ao ditar, aceita qualquer tecla de ditado e, no Windows, silencia os outros apps enquanto você fala. A **0.5.8** traz 14 correções e recursos de @Ohualtex: os pedidos de permissão esperam sua vez, cartões do Claude Desktop no Windows e sua pílula no Linux, uso do plano na ilha compacta. A **0.5.7** traz o **E-mail** para o Windows com o Outlook clássico (pesquisa, organização automática, planos de e-mail pelo chat) e um campo de pesquisa nos ajustes. A **0.5.6** conversa na sua própria assinatura de IA (Claude Code, Antigravity, Gemini CLI, Codex, Cursor, Copilot) e fala coreano e japonês. A **0.5.5** responde no seu plano Claude via Claude Code quando não há chave de API salva. A **0.5.4** traz 25 correções de confiabilidade da comunidade. A **0.5.3** traz o **WhatsApp** para a ilha (experimental), com o gateway instalado num clique. A **0.5.2** deixa o Mochi azul quando uma nova versão espera e mostra o que ela traz após a atualização; adiciona as pílulas do **GitLab e do Gitea**. A **0.5.1** avisa quando sai uma nova versão (se você concordar) e, no Windows, a instala num clique; também fala alemão e turco. A **0.5.0** alcançou o Mac: o Coucou agora é um app com sua própria janela na barra de tarefas, **ditado do Flow** em qualquer lugar (segure o Ctrl direito, fale, solte) com o Parakeet rodando offline no seu computador, o **Notetaker** para suas chamadas, e o **« OK Coucou »** para falar com o Mochi, com o Claude e a sua chave por trás. No Linux, o ditado funciona no X11 e no Wayland. A 0.4.0 pareou com o [Coucou para Android](#coucou-para-android): aprove, responda e converse pelo seu celular Android (Ajustes → Celular Android, desligado por padrão). A 0.3.0 adicionou abrir ao passar o mouse, seus próprios sons, uma cor sua para cada Mochi e o atalho para mandar o Mochi para a área de trabalho; no Linux, a pílula do Spotify com o Mochi dançando, atalhos globais no Wayland e "Abrir terminal" que traz o terminal para a frente. A 0.2.0 alcançou o Mac: Codex, Copilot CLI, Muse Code e mais seis agentes com aprovações pela ilha, respostas às perguntas do Claude, diffs ao vivo, pull requests e CI do GitHub, uso do plano, modelos locais, o guarda-roupa, o Mochi na área de trabalho, atalhos de teclado, o resumo semanal e 10 idiomas. Veja o [changelog](CHANGELOG.md).

Um PC não tem notch, então a ilha desliza da borda de cima da tela
em vez de se esconder dentro dele. Veja [`windows/README.md`](windows/README.md) para
as demais diferenças.

**Novas versões.** Se você concordar (a ilha pergunta uma vez, ou Ajustes → Geral → Atualizações), o Coucou para Windows e Linux avisa quando sai uma nova versão; no Windows, **Atualizar agora** baixa o instalador que você usou, confere o SHA-256 com o que o GitHub publica e o instala num clique. Veja [`windows/README.md`](windows/README.md#new-versions).

### Linux

O **Coucou para Linux 0.6.0** saiu (x86_64): [AppImage](https://github.com/Louis-CFM/coucou/releases/download/linux-v0.6.0/Coucou-Linux-0.6.0-x86_64.AppImage) · [.deb](https://github.com/Louis-CFM/coucou/releases/download/linux-v0.6.0/Coucou-Linux-0.6.0-amd64.deb) · [.rpm](https://github.com/Louis-CFM/coucou/releases/download/linux-v0.6.0/Coucou-Linux-0.6.0-x86_64.rpm) · [todos os arquivos e checksums](https://github.com/Louis-CFM/coucou/releases/tag/linux-v0.6.0). O AppImage mais novo está sempre em [`linux-latest`](https://github.com/Louis-CFM/coucou/releases/download/linux-latest/Coucou-Linux-x86_64.AppImage).

- **AppImage** (qualquer distribuição): `chmod +x Coucou-Linux-*.AppImage`, depois execute-o.
- **Debian / Ubuntu**: `sudo apt install ./Coucou-Linux-*.deb`
- **Fedora / openSUSE**: `sudo dnf install ./Coucou-Linux-*.rpm`

**Ubuntu 26.04 / GNOME no Wayland** — baixe o
[`coucou-linux-0.8.6_amd64.deb`](https://github.com/borges-tecnologias/coucou-linux-fork/releases/latest)
da Release (ou compile a partir de `windows/`: `npm install`, depois
`npm run tauri build -- --bundles deb`) e instale com
`sudo apt install ./coucou-linux-0.8.6_amd64.deb`. Depois disso o próprio Coucou se atualiza. Na primeira abertura o GNOME mostra
sua própria janela para confirmar os atalhos globais do Coucou (e a tecla de
segurar-para-falar do Flow): aceite. Depois você muda essas teclas em **Configurações → Teclado → Ver e
personalizar atalhos → Aplicativos → Coucou**. Se você recusou uma vez, abra o Coucou
de novo e ele pergunta outra vez. O portal só conhece o Coucou por
`/usr/share/applications/fr.louisraille.coucou.desktop`: um .deb antigo que
instalava só `Coucou.desktop` não conseguia registrar nenhum atalho.

**Tamanho e transparência da ilha** — Ajustes → Geral → **Tamanho da ilha** (75 %
a 200 %) e **Transparência da ilha** (0 % a 40 %). A ilha aberta também tem uma
alça no canto inferior direito: arraste-a para redimensionar tudo na ilha
junto, clique duas vezes para voltar a 100 %. Arraste os pontinhos no
canto inferior esquerdo para mover a ilha para qualquer lugar da tela; clique duas vezes
neles para devolvê-la ao topo central. **A pílula do Flow** na parte de baixo
da tela pode ser arrastada para qualquer lugar; um clique duplo a devolve
à borda.

**Atualizações** — o Coucou consulta as Releases de `borges-tecnologias/coucou-linux-fork`
ao abrir (e a cada 6 horas) e compara com a versão instalada. Uma versão nova aparece
numa faixa no topo da janela do Coucou (o × esconde a faixa para aquela versão) e no
cartão da ilha. Em Ajustes → Geral → Atualizações, **Verificar agora** sempre mostra as
duas versões, e, com o .deb instalado, **Atualizar agora** baixa o `.deb` da Release,
confere o SHA-256 que o GitHub calculou, instala com `pkexec apt-get` (o GNOME pede a
sua senha) e abre o Coucou de novo. **Para lançar uma versão**, publique uma Release com
a tag `vX.Y.Z` e anexe o `.deb` (ex.: `coucou-linux-0.8.5_amd64.deb`); o GitHub já anexa
o código-fonte sozinho. Sem a Release, ninguém é avisado.

**NVIDIA** — com o driver da NVIDIA, o Coucou desliga o renderizador DMA-BUF do WebKitGTK
(`WEBKIT_DISABLE_DMABUF_RENDERER=1`): ele vazava um descritor de fence da GPU a cada
quadro até a sessão congelar. Para testar o renderizador por GPU mesmo assim, abra o Coucou com
`WEBKIT_DISABLE_DMABUF_RENDERER=0 coucou`.

Confira um download com `sha256sum -c SHA256SUMS --ignore-missing`. No Arch Linux, compile com o [PKGBUILD](linux/arch/PKGBUILD); no NixOS, use o [flake](#nixos).

A ilha fica na borda de cima em compositores com layer-shell — COSMIC, KDE
Plasma, Hyprland, Sway e outros compositores wlroots. O GNOME não tem layer-shell,
então lá ele roda pelo XWayland como uma janela do tipo dock no topo da tela. Veja [`windows/README.md`](windows/README.md#linux).

### NixOS

O Coucou tem um flake Nix para `x86_64-linux` e `aarch64-linux`. Ele compila o Coucou a partir do código-fonte na sua máquina, então o primeiro build demora (cerca de 20 minutos num notebook, a maior parte Rust).

**Experimente** sem instalar nada:

```bash
nix run github:Louis-CFM/coucou
```

Flakes ainda não ativados? Adicione `--extra-experimental-features 'nix-command flakes'` depois de `nix`.

**Instale** em três linhas. No `flake.nix` do seu sistema, adicione o input e o seu módulo:

```nix
{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    coucou.url = "github:Louis-CFM/coucou";
  };

  outputs = { nixpkgs, coucou, ... }: {
    nixosConfigurations.my-machine = nixpkgs.lib.nixosSystem {
      modules = [
        ./configuration.nix
        coucou.nixosModules.default
      ];
    };
  };
}
```

Depois, no `configuration.nix`:

```nix
programs.coucou.enable = true;
programs.coucou.desktopShortcut = true;   # opcional: um lançador na sua área de trabalho
```

e `sudo nixos-rebuild switch`. O Coucou aparece no menu de aplicativos; com `desktopShortcut`, o lançador vai para a pasta da sua área de trabalho (`~/Desktop`, `~/Área de Trabalho`…) no próximo login. Não é preciso nenhum ajuste de software não livre: o módulo usa o próprio pacote do flake. Para compilar com o seu próprio nixpkgs em vez do fixado no `flake.lock` do Coucou, adicione `coucou.inputs.nixpkgs.follows = "nixpkgs";` (o flake é testado com o nixos-unstable).

Sem o módulo, o pacote é `coucou.packages.${pkgs.stdenv.hostPlatform.system}.default`, para `environment.systemPackages` ou o `home.packages` do Home Manager.

**Ou pelo overlay**, como `pkgs.coucou`. Seu nixpkgs então precisa permiti-lo (veja *Licença* abaixo):

```nix
nixpkgs.overlays = [ coucou.overlays.default ];
nixpkgs.config.allowUnfreePredicate = pkg: builtins.elem (lib.getName pkg) [ "coucou" ];
environment.systemPackages = [ pkgs.coucou ];
```

**Atualize** com `nix flake update coucou` e recompile. O input segue o `main`; para ficar nas releases, aponte-o para uma tag, como `github:Louis-CFM/coucou/linux-v0.6.0` (a partir da primeira release que tem o flake). No Linux, o cartão de atualização do próprio Coucou só leva à página da release, então ele nunca mexe no seu sistema.

**Bom saber**

- **Licença.** O pacote é marcado como não livre: o código é MIT, mas o nome, o Mochi, o ícone e os sons não são (veja [LICENSE-ASSETS.md](LICENSE-ASSETS.md)). Compilá-lo para você mesmo é permitido, e é isso que o flake faz; isso também mantém o Coucou fora dos caches públicos de binários. O módulo e os `packages` do flake o permitem por conta própria; com o overlay, sua configuração decide.
- **Os hooks do Claude Code** funcionam como em qualquer Linux. O Coucou copia seu relay para `~/.local/share/coucou/bin/` a cada abertura, então os hooks em `~/.claude/settings.json` continuam funcionando entre atualizações e coletas de lixo. **Iniciar no login** e os comandos de atalho nos Ajustes usam o `coucou` do seu `PATH`, pelo mesmo motivo.
- **As chaves de API** vão para o Secret Service. GNOME e Plasma têm um; no Hyprland, Sway e outros gerenciadores de janelas, adicione `services.gnome.gnome-keyring.enable = true;`.
- **No Wayland**, o ditado do Flow e os atalhos globais passam pelo `xdg-desktop-portal`, que os módulos de GNOME, Plasma e Hyprland do NixOS ativam para você.
- **O ícone na bandeja do GNOME** precisa da extensão AppIndicator: adicione `pkgs.gnomeExtensions.appindicator` e ative-a em Extensões. Sem ela, abra o Coucou de novo para abrir sua janela.
- **WhatsApp.** *Instalar WhatsApp* baixa o build do GOWA para Linux genérico. Se ele não iniciar (o ponto fica cinza e o `~/.local/share/coucou/coucou.log` diz `GOWA could not start`), adicione `programs.nix-ld.enable = true;` para que programas feitos para outras distribuições possam rodar.

### Compilar a partir do código-fonte

**macOS** — requisitos: macOS 15+, Xcode 16+, [XcodeGen](https://github.com/yonaskolb/XcodeGen).

```bash
brew install xcodegen
git clone https://github.com/Louis-CFM/coucou.git
cd coucou/NotchBuddy
xcodegen
open NotchBuddy.xcodeproj   # depois ⌘R
```

**Windows** — requisitos: [Rust](https://rustup.rs), Node 20+, ferramentas de build do MSVC.

```powershell
git clone https://github.com/Louis-CFM/coucou.git
cd coucou/windows
npm install
npm run pack                # o instalador fica em windows/release/
```

**Linux** — requisitos: [Rust](https://rustup.rs), Node 20+ e os pacotes de desenvolvimento do WebKitGTK,
gtk-layer-shell e appindicator (nomes do Debian/Ubuntu abaixo).

```bash
sudo apt install build-essential pkg-config \
  libwebkit2gtk-4.1-dev libgtk-layer-shell-dev libayatana-appindicator3-dev \
  librsvg2-dev libssl-dev libdbus-1-dev patchelf \
  gstreamer1.0-plugins-base gstreamer1.0-plugins-good
git clone https://github.com/Louis-CFM/coucou.git
cd coucou/windows
npm install
npm run pack                # AppImage, .deb e .rpm ficam em windows/release/
```

No NixOS, `nix develop` traz tudo isso: depois `cd windows && npm ci && npm run tauri dev`.

**Android** — requisitos: JDK 17 e o Android SDK (plataforma 35).

```bash
git clone https://github.com/Louis-CFM/coucou.git
cd coucou/android
./gradlew assembleDebug      # o APK fica em app/build/outputs/apk/debug/
```

## Configuração

No Mac, abra o Coucou pelo Dock ou pela barra de menus: a janela tem todos os ajustes em **Notch** (⌘,). No Windows e no Linux, clique no ícone do Coucou na bandeja do sistema → **Ajustes…**

| O quê | Para quê | Onde fica a chave |
|---|---|---|
| **Hooks do Claude Code** | sessões ao vivo e aprovações | **Instalar hooks** — o Coucou faz backup do `~/.claude/settings.json`, mescla seus hooks e mostra o diff antes de gravar qualquer coisa |
| **Plano Claude** *(macOS, build do GitHub)* | Medidor de uso do plano no cabeçalho do notch | **Instalar relay** em Ajustes → Agentes → Uso do plano, depois ative "Mostrar no notch" |
| **Hooks do Gemini CLI** | sessões do Gemini CLI na ilha | **Instalar hooks** em Ajustes → Gemini CLI — faz backup do `~/.gemini/settings.json` |
| **Hooks do Antigravity (agy)** | sessões do agy na ilha e *(macOS, opcional)* seus comandos aprovados pelo notch | **Instalar hooks** em Ajustes → Antigravity — faz backup do `~/.gemini/config/hooks.json`; depois ative **Aprovar comandos pelo notch** |
| **Chave de API da Anthropic** | chat e perguntas sobre arquivos | Ajustes → Anthropic API · Keychain / Gerenciador de Credenciais do Windows / Secret Service |
| **Chave de API do Google AI** *(macOS)* | chat com o Google AI (Gemini) | Ajustes → Chat — outros provedores · Keychain |
| **Chave de API da OpenAI** *(macOS)* | chat com a OpenAI | Ajustes → Chat — outros provedores · Keychain |
| **Servidor Ollama** *(macOS)* | chat com modelos locais via Ollama | Ajustes → Chat → Modelos locais → **Conectar** |
| **Servidor LM Studio** *(macOS)* | chat com modelos locais via LM Studio | Ajustes → Chat → Modelos locais → **Conectar** |
| **iPhone** *(macOS)* | sessões, aprovações, perguntas e o Mochi no seu iPhone | Ajustes → Geral → iPhone · seu iCloud privado, veja [docs/IPHONE.md](docs/IPHONE.md) |
| **Celular Android** *(build do GitHub no macOS, Windows, Linux)* | sessões, aprovações, perguntas e chat no seu celular Android | Ajustes → Celular Android · desligado por padrão, só na sua rede local, veja [android/README.md](android/README.md) |
| **Pílulas ativas** *(macOS)* | escolher quais ferramentas e agentes aparecem na ilha | Ajustes → Pílulas ativas |
| **Ditado do Flow** *(macOS, build do GitHub)* | segure uma tecla, fale, as palavras são coladas | Coucou → Flow → Ajustes · as permissões de Acessibilidade e Microfone |
| **Parakeet** *(macOS, Apple silicon)* | ditado offline, mais preciso | Coucou → Flow → Ajustes → Reconhecimento → **Baixar** (cerca de 650 MB) |
| Stripe, n8n, GitHub, Vercel, Resend, Notion, Cal.com | as pílulas de serviços | Keychain / Gerenciador de Credenciais do Windows / Secret Service, todas opcionais |
| **WhatsApp** *(build do GitHub no macOS, Windows, Linux; experimental)* | suas mensagens do WhatsApp no notch ou na ilha, e respostas | Ajustes → Integrações → WhatsApp · um gateway no seu Mac, veja [WhatsApp (experimental)](#whatsapp-experimental) |

Se o Coucou não estiver rodando, o hook encerra na hora: **o Claude Code nunca fica bloqueado.**

### WhatsApp (experimental)

*macOS (build do GitHub), e Windows e Linux desde a 0.5.3.* A pílula do WhatsApp mostra suas mensagens recebidas no notch, uma linha por conversa, e deixa você responder sem abrir o WhatsApp. O WhatsApp não tem API para contas pessoais, então o Coucou passa por um **gateway não oficial que roda no seu Mac** e fala o protocolo do WhatsApp Web: o [GOWA](https://github.com/aldinokemal/go-whatsapp-web-multidevice) (recomendado) ou o [OpenWA](https://github.com/rmyndharis/OpenWA). O Coucou só lê e envia por esse gateway.

> **Não oficial.** Use apenas na sua própria conta. O WhatsApp pode restringir uma conta que abuse dele (mensagens em massa, automação). O Coucou só responde numa conversa que escreveu para você, no máximo algumas mensagens por minuto.

**Configure em três passos, sem Terminal:**

1. **Ative.** No Coucou: Ajustes → Integrações → WhatsApp (experimental) → **Mostrar minhas mensagens do WhatsApp**.
2. **Clique em Instalar WhatsApp.** O Coucou baixa o [GOWA](https://github.com/aldinokemal/go-whatsapp-web-multidevice), o gateway open source, das releases dele no GitHub (o build para o seu Mac, cerca de 15 MB, uma vez), confere com o SHA-256 que o GOWA publica e o inicia. A partir daí ele inicia e para junto com o Coucou.
3. **Escaneie o QR code** que aparece ali mesmo: no celular, WhatsApp → Configurações → Dispositivos conectados → Conectar um dispositivo. O ponto fica verde e a pílula se preenche conforme as mensagens chegam.

O gateway fica em `~/Library/Application Support/Coucou/GOWA`, ao lado da sessão do WhatsApp que ele guarda, então você escaneia uma vez só. **Atualizar**, no mesmo lugar, pega a versão mais recente do GOWA. Esse download é a única vez que o Coucou acessa a internet para o WhatsApp, e só quando você clica. No Windows ele fica em `%LOCALAPPDATA%\Coucou\GOWA`, no Linux em `~/.local/share/coucou/GOWA`.

O Coucou informa ao gateway onde postar as novas mensagens (um pequeno servidor em `127.0.0.1`, porta 47823 por padrão, nunca acessível de outra máquina), com um segredo aleatório guardado no Keychain; cada entrega é conferida pela sua assinatura HMAC-SHA256. Se nenhuma mensagem chegar por esse caminho, o Coucou verifica a cada 20 segundos.

<details>
<summary><b>Avançado: rode o gateway você mesmo (GOWA manualmente, ou OpenWA)</b></summary>

Tudo abaixo fica em **Avançado: seu próprio gateway**, na mesma seção dos Ajustes.

**GOWA manualmente.** Baixe `whatsapp_<versão>_darwin_arm64.zip` (Apple silicon) ou `…_darwin_amd64.zip` (Intel) da [última release](https://github.com/aldinokemal/go-whatsapp-web-multidevice/releases/latest). O zip contém um binário, `darwin-arm64` ou `darwin-amd64`. Na pasta em que ele foi descompactado:

```bash
xattr -d com.apple.quarantine ./darwin-arm64
```

```bash
chmod +x ./darwin-arm64
```

```bash
./darwin-arm64 rest --host=127.0.0.1 --port=3000 --auto-download-media=false
```

Adicione `--basic-auth=usuario:senha` para protegê-lo com uma senha, e coloque o mesmo `usuario:senha` no Coucou. Mantenha `http://127.0.0.1:3000`, **Salvar**, depois **Testar conexão**. O endereço e a senha vão para o Keychain.

**OpenWA no lugar.** Inicie-o com o motor Baileys e permita que o webhook dele alcance o seu Mac, depois escolha **OpenWA** com `http://127.0.0.1:2785` e a chave de API dele (`data/.api-key` na primeira inicialização):

```bash
ENGINE_TYPE=baileys SSRF_ALLOWED_HOSTS=127.0.0.1 npm run start:prod
```

</details>

**O que ele faz**
- Uma linha por conversa: iniciais, nome, a última mensagem resumida, o número de não lidas. Fotos, mensagens de voz e documentos aparecem como um rótulo (« Foto », « Mensagem de voz », « Documento »); nada é baixado.
- Uma mensagem nova: a carinha feliz do Mochi, um som se os sons estiverem ligados, e a ilha abre conforme as regras de sempre.
- Clique numa conversa: as últimas dez mensagens e um campo de resposta. Enter envia, Shift-Enter começa uma nova linha, Esc volta.
- Confirmações de leitura só quando você abre uma conversa (ou, se você desligar isso, só quando você responde). Nunca quando uma mensagem simplesmente chega.
- Grupos ficam quietos a menos que você seja mencionado; conversas que você ignora nunca aparecem (clique com o botão direito numa linha, ou nos Ajustes); silêncio durante um Foco do macOS quando o sistema deixa o Coucou lê-lo.

**Privacidade.** O Coucou fala só com o gateway no seu Mac (e com o GitHub quando você clica em Instalar ou Atualizar, para baixar o próprio GOWA). As mensagens ficam na memória, nunca são gravadas em disco nem em log, e são esquecidas quando o Coucou fecha ou o WhatsApp é desligado. Nenhuma foto de perfil é baixada: elas ficam nos servidores do WhatsApp, então a pílula mostra iniciais.

**Limites.** Sem fotos de perfil, sem duração das mensagens de voz (nenhum dos gateways informa), sem novas conversas pelo Coucou, sem envio de mídia. O gateway precisa estar rodando para as mensagens chegarem. Seguir um Foco exige que o Coucou seja assinado com a capability Communication Notifications da Apple; até lá, esse ajuste aparece como indisponível.

### Agentes suportados

| Agente | Como se conecta (Mac) | Só no Mac? |
|---|---|---|
| Claude Code | Ajustes → Claude Code → **Instalar hooks** | Não |
| Gemini CLI | Ajustes → Gemini CLI → **Instalar hooks** | Não |
| Antigravity | Ajustes → Antigravity → **Instalar hooks** | Não |
| Cursor | Hooks instalados automaticamente junto com o Claude Code | Não |
| Codex | flag `--agent codex`; Ajustes → Codex → **Instalar hooks** | Não |
| Copilot CLI | flag `--agent copilot` + eventos em camelCase | Não |
| Muse Code | flag `--agent muse` | Não |
| OpenCode | Plugin — **Ajustes → Plugin do OpenCode → Instalar** | Não |
| Amp | Plugin — **Ajustes → Plugin do Amp → Instalar** | Não |
| Hermes | Plugin — **Ajustes → Agentes → Hermes → Instalar** | Não |
| Qualquer outro | flag `--agent <nome>`; veja [`docs/AGENTS.md`](docs/AGENTS.md) | Não |

OpenCode, Amp e Hermes usam um modelo de plugin em vez de um comando de hook. O Coucou instala o arquivo do plugin em `~/.config/opencode/plugins/`, `~/.config/amp/plugins/` e `~/.hermes/plugins/coucou/`, respectivamente. No Windows e no Linux os plugins iniciam diretamente o relay `coucou-hook` — veja [`windows/README.md`](windows/README.md#supported-agents).

Agentes rodando num servidor (VS Code Remote - SSH, um ambiente SSH no app do Claude, Codex numa máquina de desenvolvimento) podem alcançar o Coucou no seu Mac por um túnel SSH: veja [`docs/REMOTE.md`](docs/REMOTE.md).

## Coisas para experimentar

| Faça isto | O Mochi faz aquilo |
|---|---|
| Passe o mouse no notch (borda de cima no Windows e no Linux) | dá uma espiada e diz oi 👋 |
| Clique nele | abre |
| Passe o mouse no Mochi | pisca, os olhos crescem |
| Clique no Mochi | se amassa + fica irritado |
| Clique 3 vezes rápido | 😵‍💫 fica tonto por alguns segundos |
| Arraste um arquivo para a ilha | vira uma caixa e o engole |
| Arraste o Mochi para uma janela *(macOS)* | anexa-a como contexto |
| Clique no nome do modelo acima da caixa de chat *(macOS)* | troca de provedor ou modelo de IA |
| Diga « OK Coucou, toca uma música » *(macOS)* | escuta, pensa e faz |
| Segure o ⌥ direito e fale, em qualquer app *(macOS)* | o Mochi escuta na pílula, suas palavras são coladas |
| Passe o mouse na pílula na parte de baixo da tela *(macOS)* | abre uma barra de ferramentas: ditar, gravar uma chamada, abrir o Coucou |

## Como funciona

**macOS**

- **Ilha**: um `NSPanel` sem bordas colado ao notch, controlado por uma pequena máquina de estados (`hidden → petit → home`).
- **Personagem**: desenhado com `Canvas` + `TimelineView` do SwiftUI a 60 fps — corpo de squircle, olhos projetados numa esfera, animações de mola. Sem Rive, sem Lottie, sem imagens.
- **O quarto do Mochi**: uma única imagem pintada, com o que se mexe desenhado por cima num `Canvas` (o clima recortado no vidro da janela por uma máscara, a tela, o relógio, a planta, a porta, o Mochi). As regras estão em `MochiRoom.swift`, testadas por `scripts/test-mochi-room.sh`.
- **Claude Code**: um pequeno script `nb-hook` recebe os eventos de hook e os repassa por um socket Unix ao app. Para aprovações ele espera o seu clique e depois responde ao hook.
- **Integrações**: pollers leves, pausados quando ninguém está olhando.
- **Pílulas declaradas**: `PillCatalog.swift` é a única fonte da verdade — cada pílula (ferramentas de programação, agentes, provedores de IA, serviços) é declarada ali com seu ID, cor e categoria.
- **Sons**: 28 WAVs curtos tocados por `AVAudioPlayer`s pré-carregados.

O app do macOS é Swift 6 / SwiftUI / AppKit nativo com **zero dependências de terceiros**.

**iPhone**

- Um app SwiftUI nativo que compartilha com o Mac o motor do Mochi, as pílulas e o motor de diff, via `CoucouKit`.
- O Mac publica sessões, turnos e serviços numa zona privada do CloudKit no seu iCloud (campos sensíveis criptografados com suas chaves do iCloud); o iPhone os lê e devolve decisões, respostas e instruções, que o Mac só aplica quando correspondem ao que ele está esperando.
- As Live Activities são iniciadas e atualizadas por pushes APNs via [`relay/`](relay/), um Cloudflare Worker sem estado que guarda a chave APNs e só vê o nome e o estado do agente.

**Windows**

- Um app [Tauri 2](https://tauri.app) (Rust + TypeScript): a ilha é uma janela transparente, sempre no topo, que nunca rouba o foco; o Mochi é desenhado em Canvas 2D com as mesmas formas, tempos e sons do Mac.
- Os hooks do Claude Code passam por um pequeno `coucou-hook.exe` e um named pipe; as chaves ficam no Gerenciador de Credenciais do Windows.
- Detalhes e diferenças em [`windows/README.md`](windows/README.md).

**Linux**

- O mesmo app Tauri do Windows. No Wayland a ilha é um overlay gtk-layer-shell
  ancorado na borda de cima, e o clique atravessa pela sua região de entrada.
- Os hooks do Claude Code passam pelo mesmo `coucou-hook`, por um socket Unix em
  `$XDG_RUNTIME_DIR`; as chaves ficam no Secret Service.

**Android**

- Um app nativo em Kotlin e Jetpack Compose; o Mochi é desenhado em código, portado do app do Windows, com suas roupas e sons.
- A conexão com o celular (`windows/src-tauri/src/phone_link`) é um servidor opcional no app do Windows e do Linux, só na sua rede local: TLS com um certificado fixado no pareamento, um código de pareamento que "Parear de novo" substitui (e desconecta todos os celulares), e aprovações vinculadas ao pedido exato que o computador está esperando. O protocolo está em [`docs/ANDROID_LINK.md`](docs/ANDROID_LINK.md).

## Contribuindo

Issues e PRs são muito bem-vindos — novas integrações, novas expressões, novos sons, correções de bugs. Veja o [CONTRIBUTING.md](CONTRIBUTING.md).

Quer adicionar ou melhorar uma tradução? Abra um PR com mudanças em `NotchBuddy/Resources/Localizable.xcstrings`.

## Créditos

Feito por [Louis Raillé](https://louisraille.fr) com o Claude Code. Próximo passo: [Botan](https://louisraille.fr/botan), o Mochi na vida real.
Coucou para Android e a conexão com o celular por [Rhytam Biswas (@Rhytam23)](https://github.com/Rhytam23).
Obrigado a todos que enviaram um pull request — veja os [contribuidores](https://github.com/Louis-CFM/coucou/graphs/contributors).
Inspirado nos conceitos de companheiros de notch compartilhados por estúdios de design — este projeto é independente e não tem vínculo com nenhum deles.

## Licença

- **Código:** [MIT](LICENSE) — use, faça fork, aprenda com ele, só mantenha o aviso de copyright. O app Android e a conexão com o celular são © Rhytam Biswas, também sob MIT ([android/LICENSE](android/LICENSE)).
- **Nome, personagem Mochi, ícone, sons e mídias:** © Louis Raillé, todos os direitos reservados — veja [LICENSE-ASSETS.md](LICENSE-ASSETS.md). Vai distribuir seu próprio fork? Dê a ele seu próprio nome e personagem.

<div align="center">

**Se o Mochi te fez sorrir, uma ⭐ ajuda muito.**

[Site](https://louis-cfm.github.io/coucou/) · [Botan](https://louisraille.fr/botan) · [Privacidade](https://louis-cfm.github.io/coucou/privacy.html) · [Termos](https://louis-cfm.github.io/coucou/terms.html) · [Suporte](https://louis-cfm.github.io/coucou/support.html)

</div>
# coucou-linux-fork
