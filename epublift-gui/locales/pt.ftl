# ePubLift desktop — português. Mesmos ids que en.ftl.

app-title = ePubLift

## Modos
mode-validate = Validar
mode-library = Biblioteca
mode-repair = Reparar
mode-metadata = Metadados
mode-optimize = Otimizar
mode-ereader = Leitor de e-books
mode-archive = Arquivo
mode-restore = Restaurar
mode-import = Criar EPUB
nav-modes = Modos
nav-settings = Definições
coming-soon = Chega numa versão posterior

## Validar
choose-folder = Escolher pasta…
validate = Validar
stop = Parar
no-folder = Sem pasta
lib-hint = { $n ->
    [one] · { $n } livro · largue aqui uma pasta
   *[other] · { $n } livros · largue aqui uma pasta
}
check-all = Verificar tudo
lib-start = Escolha a pasta dos seus livros
lib-start-hint = A sua biblioteca é uma pasta de livros EPUB. O ePubLift lembra-se deles e só volta a verificar o que muda. Os livros ficam onde estão.
tile-ready = Prontos
tile-problems = Problemas
tile-repair = Reparação
repair-auto = Auto
repair-manual = Manual
repair-auto-tip = Reparar pode corrigir algo nestes livros.
next-by-hand = Correção manual
by-hand-tip = Sem correção automática: uma pessoa tem de decidir. A lista de ocorrências mostra o que está errado.
col-author = Autor
col-lang = Idioma
col-next = Próximo passo
col-done = Feito
done-repaired = Reparado
done-optimized = Otimizado
done-metadata = Editado
tile-books = Livros
tile-warnings = Avisos
tile-errors = Erros
progress-ready = Pronto
progress-checking = A verificar { $done } de { $total }
progress-done = { $total ->
    [one] Concluído · { $total } livro em { $secs } s
   *[other] Concluído · { $total } livros em { $secs } s
}
col-title = Título
col-format = Formato
col-size = Tamanho
status-valid = Válido
status-warnings = Com avisos
status-errors = Com erros
status-unreadable = Ilegível
status-checking = A verificar
status-not-checked = Por verificar
sev-fatal = FATAL
sev-error = ERRO
sev-warning = AVISO
detail-counts = · { $errors ->
    [one] { $errors } erro
   *[other] { $errors } erros
}, { $warnings ->
    [one] { $warnings } aviso
   *[other] { $warnings } avisos
} · { $ms } ms
detail-none = Sem ocorrências.
detail-empty = Selecione um livro para ver as ocorrências.
open-in-repair = Abrir em Reparar
size-mb = { $mb } MB
val-empty = Abra um livro ou largue-o aqui
val-hint = · largue outro livro para o verificar em vez deste
val-start-hint = Validar verifica um livro e não guarda nada. Para guardar livros e ver os seus problemas quando quiser, ponha-os na sua biblioteca.
val-many = { $n ->
    [one] { $n } item largado: Validar verifica um livro de cada vez.
   *[other] { $n } itens largados: Validar verifica um livro de cada vez.
}
val-next = Próximo passo: { $mode }
open-in-library = Abrir em Biblioteca
check-first = Verificar o primeiro
tile-epub = EPUB
tile-missing = Metadados em falta
copy-to-library = Copiar para a biblioteca
in-library = Na biblioteca
choose-library = Escolher pasta da biblioteca…
copied-to-library = Copiado para a biblioteca como { $file }
library-note = Os livros da sua biblioteca são verificados de novo sempre que mudam.

## Metadados
open-book = Abrir livro…
prev-book = Livro anterior
next-book = Livro seguinte
step-unsaved = Alterações por guardar: guarde ou reverta primeiro
meta-empty = Abra um livro ou selecione um em Biblioteca
meta-drop = Largue aqui um EPUB
meta-pick-validate = Escolher em Biblioteca
meta-start-hint = Ou, em Biblioteca, clique com o botão direito num livro e escolha Abrir em Metadados. O livro escolhido lá abre ao passar para Metadados.
meta-file = · EPUB { $version } · { $mb } MB
no-cover = Sem capa
replace-cover = Substituir capa…
f-title = Título
f-subtitle = Subtítulo
subtitle-epub3 = Só EPUB 3
f-author = Autor
f-translator = Tradução
f-editor = Edição
f-illustrator = Ilustração
f-sort-as = Ordenar como
f-language = Idioma
blang-none = Não indicada
blang-use = Usar «{ $tag }»
f-published = Publicado
# Published date: month names and weekdays (Monday first), space-separated.
cal-months = janeiro fevereiro março abril maio junho julho agosto setembro outubro novembro dezembro
cal-months-day = { cal-months }
cal-weekdays = seg ter qua qui sex sáb dom
date-day = { $d } de { $month } de { $y }
date-month = { $month } de { $y }
date-none = Não indicada
date-year = Só o ano
date-month-only = Só o mês
date-clear = Limpar
f-publisher = Editora
f-series = Série
f-isbn = ISBN
f-identifier = Identificador
f-subjects = Assuntos
f-description = Descrição
desc-rich-note = Mostrada como texto simples: ao editá-la perdem-se itálico, negrito e ligações
fill-gaps = Preencher a partir da Open Library
fill-gaps-google = Preencher a partir do Google Books
enrich-busy = A procurar o ISBN { $isbn }…
enrich-no-isbn = Introduza primeiro um ISBN válido: a procura é feita por ISBN
enrich-isbn-digit = O último dígito do ISBN não corresponde aos outros: com estes dígitos devia terminar em { $digit }
enrich-off = Open Library e Google Books estão desligados nas Definições
enrich-done = Preenchido a partir de { $provider }: { $fields }. Verifique e guarde.
enrich-nothing = { $provider }: nada para os campos vazios
enrich-lang = alguns campos ignorados: a edição encontrada está noutra língua
enrich-failed = A procura falhou: { $reason }
missing = { $n ->
    [one] Falta { $n } campo
   *[other] Faltam { $n } campos
}
revert = Reverter
save = Guardar

## Definições
settings = Definições
restore-defaults = Repor predefinições
apply-at-once = As alterações aplicam-se de imediato
sec-appearance = Aspeto
s-theme = Tema
theme-system = Sistema
theme-light = Claro
theme-dark = Escuro
theme-rosegold = Rosa
theme-gold = Dourado
s-text-size = Tamanho do texto
size-small = Pequeno
size-normal = Normal
size-large = Grande
s-language = Idioma
lang-system = Sistema ({ $name })
sec-updates = Atualizações
s-check = Verificar
upd-launch = Ao abrir
upd-daily = Diariamente
upd-weekly = Semanalmente
upd-never = Nunca
upd-note = Lê a lista de versões no github.com; não envia nada sobre si nem sobre os seus livros. Uma versão nova só é instalada quando pede, e só se a assinatura for válida: Atualizar e reiniciar coloca-a no lugar da app; se a pasta da app não permitir escrita, Transferir guarda-a em Transferências. Conforme esta versão: uma versão de teste segue Beta, uma versão oficial segue Estável.
upd-store = Esta app veio da Microsoft Store, que instala as suas atualizações. O ePubLift não as procura por si.
s-channel = Canal
upd-ch-build = Conforme esta versão
upd-ch-stable = Estável
upd-ch-beta = Beta
upd-check-now = Verificar agora
upd-checking = A verificar…
upd-newest = { $version } é a versão mais recente.
upd-failed = Não foi possível verificar: { $reason }
upd-available = Saiu o ePubLift { $version }
upd-beta = beta
upd-notes = Novidades
upd-download = Transferir
upd-install = Atualizar e reiniciar
upd-installing = A atualizar…
upd-install-failed = Não foi possível substituir a app ({ $reason }); guardada em Transferências: { $file }
upd-restart = O ePubLift foi atualizado. Saia e abra-o de novo.
upd-move-app = Mova o ePubLift para Aplicações para o atualizar no lugar.
upd-page = Página da versão
upd-later = Mais tarde
upd-skip = Ignorar esta versão
upd-close = Fechar
upd-downloading = A transferir…
upd-downloaded = Transferido: { $file }
upd-dl-failed = Não foi possível transferir: { $reason }
upd-bad-sig = A assinatura da transferência não é válida; não foi guardada.
upd-no-file = Esta versão ainda não tem um ficheiro assinado para este computador; a página da versão tem.
upd-replace = Saia do ePubLift e substitua-o pelo novo.
upd-no-notes = Esta versão não tem notas.
sec-processing = Processamento
s-cores = Núcleos
cores-note = O trabalho em lote usa por omissão todos os núcleos menos dois.
sec-output = Saída
s-save-to = Guardar em
save-next = Junto ao livro
save-folder = Nesta pasta
s-folder = Pasta
s-file-name = Nome
name-keep = Como o ficheiro
name-title-author = Título - Autor
name-author-title = Autor - Título
name-isbn = No fim do nome
s-ascii = Só ASCII
name-example = Exemplo: { $file }
choose = Escolher…
s-target = Destino
s-image-format = Formato de imagem
s-quality = Qualidade da imagem
s-compression = Compressão
comp-balanced = Equilibrada
comp-smallest = A menor (lenta)
comp-smallest-note = Os ficheiros mais pequenos, com uma codificação muito mais longa: no AVIF cerca de sete vezes mais, minutos num livro com muitas imagens. A qualidade da imagem mantém-se. Otimizar mostra o progresso, e Parar termina sem escrever nada.
s-fonts = Fontes
fonts-cut = Reduzir ao livro
fonts-cut-note = Cada fonte incorporada guarda só os caracteres que o livro usa. Uma fonte que desenharia o livro de outra forma, ou cuja licença o proíbe, fica como está. Algumas licenças de fontes proíbem alterá-las.
img-keep = Deixar como estão
opt-34-note = O EPUB 3.4 é um rascunho: experimental, e nem todos os leitores o suportam ainda.
sec-metadata = Metadados
s-on-save = Ao guardar
msave-keep = Manter o original
msave-over = Substituir o original
s-open-library = Open Library
s-google-books = Google Books
look-up = Procurar campos em falta
s-api-key = Chave de API
api-key-hint = Opcional, para mais pedidos
sec-ocr = Reconhecimento de texto (OCR)
s-models = Modelos
models-ready = Transferidos · { $mb } MB
delete-models = Apagar modelos

## Save
save-done = Guardado como { $file }
save-updated = { $file } atualizado
save-over-note = Guardar substitui o original
save-over-name = Guardar substitui o original, novo nome: { $file }
save-renamed = Novo nome: { $file }
save-nothing = Nada para guardar: nenhum campo mudou
save-required = { $field } não pode ficar vazio: o EPUB exige-o
save-removes = Guardar retira do livro: { $fields }
save-bad-isbn = Não guardado: o ISBN não é válido
save-isbn-digit = Não guardado: o último dígito do ISBN não corresponde aos outros; com estes dígitos devia terminar em { $digit }
save-isbn-uid = Não guardado: o ISBN é também o identificador do livro. Escolha outro identificador e guarde; depois limpe o ISBN.
save-bad-series = Não guardado: o número da série tem de ser um número (4, 2.5, 1-6) e precisa de um nome de série
save-bad-cover = Não guardado: a capa tem de ser JPEG ou PNG até 10 MB
save-worse = Não guardado: o resultado tinha mais erros do que o livro
save-failed = Não guardado: { $reason }
cover-new = Capa nova: { $file } · { $kb } KB
folder-none = Nenhuma pasta escolhida

## Report
all-findings = Todas as ocorrências ({ $n })
save-report = Guardar relatório…
filter-all = Tudo
filter-errors = Erros
filter-warnings = Avisos
report-saved = Relatório guardado como { $file }
more-kinds = { $n ->
    [one] + { $n } tipo mais
   *[other] + { $n } tipos mais
}

## Table
search-hint = Procurar
search-clear = Limpar a pesquisa
shown = { $shown } de { $total } visíveis

## Book actions
reveal-finder = Mostrar no Finder
reveal-folder = Mostrar na pasta
revalidate = Validar de novo
move-to-trash = Mover para o Lixo
move-to-bin = Mover para a Lixeira
trashed = { $file } movido para o Lixo
binned = { $file } movido para a Lixeira
undo = Desfazer
trash-failed = Não movido: { $reason }
put-back-failed = Não restaurado: { $reason }
open-in-metadata = Abrir em Metadados

## Validation profile
sec-validation = Validação
s-profile = Perfil
profile-none = Padrão
profile-dict = Dicionário
profile-edupub = EDUPUB
profile-idx = Índice
profile-preview = Pré-visualização
profile-note = Verifica também livros escritos segundo uma especificação de extensão EPUB. A maioria dos livros precisa de Padrão.
profile-on = Perfil: { $name }

## Next step
go-repair = Continuar em Reparar
missing-fields = Falta: { $fields }

## Unique identifier
uid-none = Nenhum
uid-new-isbn = Criar um novo a partir do ISBN
uid-new-short = Novo:
uid-new-random = Criar um novo aleatório (ao guardar)

## Library
summary-checked = Verificados { $new } novos e { $changed } alterados
summary-moved = { $n } movidos
summary-gone = { $n } já não estão
up-to-date = Atualizado · { $total } livros
rules-changed = Regras alteradas (epubveri { $version }): verificar de novo os { $n } livros? Cerca de { $secs } s
recheck-all = Verificar de novo
later = Mais tarde

## Repair (texts shared with the web page)
rep-working = A processar…
rep-h-nothing = Nada a corrigir automaticamente
rep-h-nothing-valid = Nada a reparar
rep-nothing = Este livro tem problemas, mas nenhum tem uma correção segura — precisam que uma pessoa decida. Execute o Validar para os ver.
rep-nothing-valid = Este EPUB já passa na validação. ✓
rep-plan = Correções disponíveis: { $n } — seguras: { $s }, decisão sua: { $d }.
rep-select-all = Selecionar tudo
rep-select-safe = Só as seguras
rep-apply = Aplicar as selecionadas ({ $n })
rep-tier-safe = Segura
rep-tier-decide = Decisão sua
rep-out-applied = Corrigido
rep-out-skipped = Ignorado
rep-out-reverted = Desfeito
rep-reverted-for = Desfeito automaticamente: acrescentava um resultado { $f }.
rep-none-applied = Nenhuma correção foi aplicada; o livro não mudou.
rep-valid = O livro reparado passa na validação.
rep-revealed = Surgiram resultados que sempre estiveram no livro: { $n }. Uma correção deixou o validador verificar uma parte pela primeira vez.
rep-again = Procurar mais correções →
tile-fatal = Fatais
rep-planning = A procurar correções…
rep-not-valid = Restam problemas que uma pessoa tem de decidir: Validar mostra-os.
rep-start-hint = Ou, em Biblioteca, escolha um livro com erros e passe para Reparar.

## Optimize
open-in-optimize = Abrir em Otimizar
open-in-ereader = Abrir em Leitor de e-books
go-optimize = Continuar em Otimizar
go-metadata = Continuar em Metadados
tile-size = Tamanho
tile-size-after = Depois
tile-change = Variação
opt-blocked-h = Ainda não pode ser otimizado
opt-blocked-repair = Este livro tem { $n } erros. Um livro com erros não é otimizado: convertê-lo pode piorá-lo. Repare-o primeiro.
opt-blocked-meta = Este livro tem { $n } erros e os metadados essenciais estão incompletos. Complete primeiro os metadados e depois repare-o: um livro com erros não é otimizado, convertê-lo pode piorá-lo.
opt-copy-note = Nada é escrito até guardar; depois como ficheiro novo, o original mantém-se.
opt-over-note = Nada é escrito até guardar; depois sobre o original.
opt-warnings = Tem { $n } avisos; não impedem a otimização.
opt-missing = Metadados em falta: { $fields }. Otimizar não os pode acrescentar; Metadados pode.
opt-settings = Alterar nas Definições
opt-checking = A verificar o livro…
opt-working = A otimizar…
opt-images = { $n } de { $total } imagens convertidas
opt-stop = Parar
opt-stopped = Parado. Nada foi escrito.
opt-images-progress = imagens: { $n } de { $total }
opt-warnings-after = Restam { $n } avisos
opt-worse = Não guardado: o livro otimizado teria { $n } erros.
opt-start-hint = Ou, em Biblioteca, escolha um livro válido e passe para Otimizar.
why-h = Porque mudou o tamanho
why-images = Imagens: { $n } de { $total } convertidas
why-images-kept = Imagens: mantidas como estão, empacotadas de novo
why-added = Ficheiros que o EPUB 3 exige: { $files }
why-removed = Ficheiros já não necessários: { $files }
why-changed = Ficheiros de texto, estilo e pacote adaptados ao EPUB 3
why-changed-kobo = Ficheiros de texto com as marcas de páginas e estatísticas do Kobo, adaptados ao EPUB 3
why-packaging = Ficheiros inalterados, comprimidos de novo
save-copy = Guardar como cópia
cancel = Descartar
preview-ready = Ainda não guardado: guarde ou descarte
opt-nothing-h = Este livro já está otimizado
opt-nothing = Com as definições atuais nada mudaria nele; não há nada para guardar.

## About
about = Sobre
about-back = Voltar
rp-title = Comunicar um problema
rp-intro = Diga-nos o que estava a fazer e o que correu mal. Abaixo está tudo o que vai com a sua nota: a versão da app, o seu sistema, as definições que moldam o resultado, a estrutura do livro aberto (nunca o texto) e os erros mostrados desde que a app abriu. Nada sai do seu computador até o abrir no GitHub ou o copiar.
rp-crash = O ePubLift fechou inesperadamente da última vez. Comunicá-lo ajuda-nos a corrigir; os detalhes da falha estão abaixo.
rp-note = A sua nota
rp-note-hint = O que fez, e o que aconteceu?
rp-with-name = Incluir o nome do ficheiro do livro
rp-sent = O que é enviado
rp-github = Abrir no GitHub
rp-copy = Copiar
rp-copied = Copiado. Cole-o no MobileRead ou num e-mail.
rp-public = Uma comunicação no GitHub é pública.
about-desktop = Desktop
about-what = Uma caixa de ferramentas EPUB para leitores e editores, escrita em Rust: valide, complete os metadados, repare e otimize os seus livros.
about-license = O ePubLift é software livre: pode redistribuí-lo e/ou modificá-lo nos termos da GNU Affero General Public License, versão 3 ou (à sua escolha) qualquer versão posterior. É fornecido SEM QUALQUER GARANTIA.
about-license-text = Texto da licença
about-third-party = Licenças de terceiros
about-third-party-n = Licenças de terceiros ({ $n })
about-source = Código-fonte
about-privacy-h = Privacidade
about-privacy = O ePubLift funciona neste computador; os seus livros nunca são enviados. Só duas coisas usam a Internet: a verificação de atualizações pergunta ao github.com se há uma versão nova; Preencher envia, quando pede, o ISBN de um livro ao Open Library ou ao Google Books. Nenhuma envia os seus livros.
about-privacy-store = O ePubLift funciona neste computador; os seus livros nunca são enviados. Só uma coisa usa a Internet: Preencher envia, quando pede, o ISBN de um livro ao Open Library ou ao Google Books. Não envia os seus livros. A Microsoft Store atualiza a app.
about-support-h = Apoie o ePubLift
about-support = O ePubLift é gratuito e continuará a sê-lo, sem anúncios nem rastreio. Se lhe for útil, pode apoiar o seu desenvolvimento.

## eReader
ere-run = Preparar para Kobo
ere-note = Cria uma cópia Kobo (.kepub.epub) com as marcas de páginas e estatísticas de leitura do Kobo; o livro em si mantém-se. Nada é escrito até guardar.
ere-blocked-h = Ainda não está pronto para um leitor
ere-blocked-repair = Este livro tem { $n } erros. Um livro com erros não é convertido para um leitor: pode piorá-lo. Repare-o primeiro.
ere-blocked-meta = Este livro tem { $n } erros e os metadados essenciais estão incompletos. Complete primeiro os metadados e depois repare-o: um livro com erros não é convertido para um leitor.
ere-missing = Metadados em falta: { $fields }. Aparecem vazios na biblioteca do leitor; Metadados pode acrescentá-los.
ere-worse = Não guardado: a cópia Kobo teria { $n } erros.
ere-working = A preparar a cópia Kobo…
kobo-webp-note = O Kobo só mostra imagens WebP com o plugin WebP instalado; sem ele ficam em branco. Deixe-as como estão se o seu Kobo não o tiver.
s-book-styles = Estilos do livro
kobo-styles-kept = Mantidos
kobo-styles-kepubify = Como o kepubify
img-jpeg-note = As imagens WebP, AVIF e JPEG XL passam a JPEG (PNG se sem perdas ou transparentes); as JPEG e PNG ficam como estão. O livro pode aumentar.
ere-start-hint = Ou, em Biblioteca, escolha um livro válido e passe para Leitor de e-books.
opt-errors-stay = Este livro tem { $n } erros que Reparar não consegue corrigir: só uma pessoa consegue. Otimizar não os corrige e ficam no livro; o resultado só é guardado se nenhum tipo de erro aumentar.
ere-errors-stay = Este livro tem { $n } erros que Reparar não consegue corrigir: só uma pessoa consegue. A cópia Kobo mantém-nos; só é guardada se nenhum tipo de erro aumentar.
opt-run-anyway = Otimizar mesmo assim
ere-run-anyway = Preparar para Kobo mesmo assim
opt-errors-left = Restam { $n } erros, todos já no livro
opt-alt-revealed = O EPUB 3 pede texto alternativo em { $n } imagens, o que o EPUB 2 não verificava
opt-rose = Não guardado: otimizar teria acrescentado erros destes tipos: { $kinds }
ere-rose = Não guardado: a cópia Kobo teria acrescentado erros destes tipos: { $kinds }
arc-archive = Arquivar
open-archive = Abrir arquivo…
arc-empty-restore = Abra um arquivo .eparc
arc-start-hint-archive = O livro é comprimido num arquivo .eparc mais pequeno; o próprio livro não é alterado.
arc-start-hint-restore = O livro num arquivo .eparc é devolvido como EPUB, com cada ficheiro verificado face ao arquivo.
arc-note-archive = Nada é escrito até guardar. Antes de ser proposto, o arquivo é reaberto aqui e cada ficheiro comparado com o do livro.
arc-note-restore = Nada é escrito até guardar. Cada ficheiro é verificado com a soma de verificação registada no arquivo.
arc-verified-archive = Reaberto para verificar: os { $n } ficheiros do livro voltaram byte a byte.
arc-verified-restore = Os { $n } ficheiros correspondem às somas de verificação do arquivo.
arc-content-exact = O conteúdo é o mesmo; o contentor .epub é escrito de novo, por isso o ficheiro como um todo pode não ser idêntico.
arc-restored-valid = O livro restaurado passa a validação.
arc-restored-errors = O livro restaurado tem { $n } erros; já os tinha quando foi arquivado.
arc-working-archive = A arquivar e verificar…
arc-working-restore = A restaurar…
open-in-archive = Abrir em Arquivo
arc-drop-restore = Largue aqui um arquivo .eparc
about-engines-h = Motores
eng-epubveri = Validador: verifica o livro segundo a especificação EPUB
eng-epubsana = Reparador: propõe correções e aplica as que escolher
eng-imagoverto = Imagens: converte-as e mantém o original quando é melhor
eng-kepubverto = Kobo: prepara a cópia para o leitor (.kepub.epub)

## Repair all and Organize by author
lib-cancel = Cancelar
ok = OK
bat-key = { $n ->
    [one] Reparar este livro
   *[other] Reparar estes { $n } livros
}
bat-ask = { $n ->
    [one] Reparar 1 livro no próprio ficheiro? O original vai para { $folder }
   *[other] Reparar { $n } livros no próprio ficheiro? Os originais vão para { $folder }
}
bat-go = Correções seguras
bat-go-all = Todas as correções
bat-running = A reparar { $done } de { $total }…
bat-repaired = { $n ->
    [one] 1 livro reparado
   *[other] { $n } livros reparados
}
bat-left = { $n ->
    [one] 1 ainda tem erros
   *[other] { $n } ainda têm erros
}
bat-untouched = { $n ->
    [one] 1 precisa de uma decisão em Reparar
   *[other] { $n } precisam de uma decisão em Reparar
}
bat-unchanged = { $n ->
    [one] 1 sem nada a corrigir
   *[other] { $n } sem nada a corrigir
}
bat-failed = { $n } falharam: { $reason }
bat-stopped = parado
bat-show = Mostrar originais
bat-undone = { $n ->
    [one] 1 original reposto
   *[other] { $n } originais repostos
}
organize = Organizar por autor
org-reading = A ler autores: { $done } de { $total }
org-plan = { $n ->
    [one] 1 livro
   *[other] { $n } livros
} em { $folders ->
    [one] 1 pasta de autor
   *[other] { $folders } pastas de autor
}
org-in-place = { $n } já no sítio
org-no-author = { $n ->
    [one] 1 sem autor fica
   *[other] { $n } sem autor ficam
}
org-nothing = Cada livro está na pasta do seu autor
org-go = { $n ->
    [one] Mover 1 livro
   *[other] Mover { $n } livros
}
org-moving = A mover livros…
org-moved = { $n ->
    [one] 1 livro movido
   *[other] { $n } livros movidos
}
org-failed = { $n } não movidos: { $reason }
org-undone = { $n ->
    [one] 1 livro devolvido ao lugar
   *[other] { $n } livros devolvidos ao lugar
}
org-style-name = Nome Apelido
org-style-sort = Apelido, Nome
col-folder = Pasta
col-file = Ficheiro
col-now-in = Agora em

# Library: Rename files and Edit metadata of N books
bulk-rename-key = Renomear
bulk-edit-key = Editar metadados
bulk-scope-chosen = { $n ->
    [one] O livro selecionado
   *[other] Os { $n } livros selecionados
}
bulk-scope-shown = { $n ->
    [one] O livro mostrado
   *[other] Os { $n } livros mostrados
}
bulk-scope-all = Nenhuma seleção: os { $n } livros mostrados
tick-row = Selecionar este livro; com Shift, também os do meio
tick-all = Selecionar todos os livros mostrados
tick-none = Limpar a seleção
chosen-count = { $n ->
    [one] 1 selecionado
   *[other] { $n } selecionados
}
bulk-rename-menu = { $n ->
    [one] Renomear…
   *[other] Renomear { $n } livros…
}
bulk-edit-menu = { $n ->
    [one] Editar metadados de 1 livro…
   *[other] Editar metadados de { $n } livros…
}
bulk-reading = Lendo metadados: { $done } de { $total }
bulk-by-title = Título - Autor
bulk-by-author = Autor - Título
bulk-rename-plan = { $n ->
    [one] 1 nome novo
   *[other] { $n } nomes novos
}
bulk-same-name = { $n } já têm este nome
bulk-no-title = { $n ->
    [one] 1 sem título mantém o nome
   *[other] { $n } sem título mantêm o nome
}
bulk-unreadable = { $n } não puderam ser lidos
bulk-rename-nothing = Todos os livros já têm este nome
bulk-rename-go = { $n ->
    [one] Renomear 1 livro
   *[other] Renomear { $n } livros
}
bulk-form = { $n ->
    [one] Editar 1 livro
   *[other] Editar { $n } livros
}
bulk-form-hint = { $n ->
    [one] Mude estes campos neste livro. Um campo em Manter fica como está.
   *[other] Mude estes campos nos { $n } livros. Um campo em Manter fica como cada livro o tem.
}
bulk-keep = Manter
bulk-set = Definir como
bulk-clear = Limpar
bulk-number = Numerar a partir de
bulk-add = Adicionar
bulk-remove = Remover
bulk-replace = Substituir por
f-series-number = Número na série
bulk-hint-list = Separe com ;
bulk-hint-language = ex.: en, tr, pt-BR
bulk-rename-too = Renomear também os arquivos
bulk-preview = Pré-visualizar
bulk-back = Voltar
bulk-empty = Um campo a definir precisa de um valor
bulk-bad-number = O primeiro número da série deve ser um número inteiro
bulk-bad-language = O idioma não é uma etiqueta de idioma (en, tr, pt-BR)
bulk-nothing-chosen = Escolha um campo para mudar, ou Renomear também os arquivos
bulk-file-name = Nome do arquivo
bulk-change = { $n ->
    [one] 1 livro muda
   *[other] { $n } livros mudam
}
bulk-same = { $n } já têm estes valores
bulk-refused-n = { $n } ignorados
bulk-refused = ignorado
bulk-refused-required = ignorado: um livro precisa de título e idioma
bulk-refused-series = ignorado: um número precisa do nome da série
bulk-nothing = Nada a mudar
bulk-backup = os originais vão para { $folder }
bulk-save = { $n ->
    [one] Salvar 1 livro
   *[other] Salvar { $n } livros
}
bulk-saving = Salvando { $done } de { $total }…
bulk-saved = { $n ->
    [one] 1 livro salvo
   *[other] { $n } livros salvos
}
bulk-renamed = { $n ->
    [one] 1 renomeado
   *[other] { $n } renomeados
}
bulk-worse = { $n } ficaram como estavam: salvar adicionaria erros
bulk-undone = { $n ->
    [one] 1 livro restaurado
   *[other] { $n } livros restaurados
}
col-new-name = Nome novo
col-now = Agora
col-book = Livro
col-field = Campo
col-new = Novo
