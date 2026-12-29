<div align="center">

<img src="frontend/public/favicon.svg" width="72" alt="Логотип Dub Studio"/>

# Dub Studio

**Бесплатная офлайн ИИ-студия дубляжа видео для Windows — переозвучивает любой ролик на другой язык с клоном голоса, переведёнными субтитрами и локализацией вшитого текста. 100% локально, ноль Python: один нативный `.exe` (Rust + C++/CUDA); все модели и движки качаются кнопкой.**

[![License](https://img.shields.io/github/license/timoncool/dub-studio?style=flat-square)](LICENSE)
[![Stars](https://img.shields.io/github/stars/timoncool/dub-studio?style=flat-square)](https://github.com/timoncool/dub-studio/stargazers)
[![Latest release](https://img.shields.io/github/v/release/timoncool/dub-studio?include_prereleases&style=flat-square)](https://github.com/timoncool/dub-studio/releases)
[![Downloads](https://img.shields.io/github/downloads/timoncool/dub-studio/total?style=flat-square)](https://github.com/timoncool/dub-studio/releases)

[English](README.md) · **Русский** · [中文](README.zh.md) · [Español](README.es.md) · [Português](README.pt.md) · [Français](README.fr.md)

### [🌐 Живое демо и showcase «до/после» →](https://timoncool.github.io/dub-studio/)



</div>

## Как это выглядит

**[▶ Смотреть showcase «до/после» на сайте →](https://timoncool.github.io/dub-studio/#showcase)** — реальные ролики, продублированные локально на GPU: разные видео, режимы и языки.

| ![dub](docs/shots/mode-dub-ru.png) | ![voiceover](docs/shots/mode-voiceover-es.png) | ![dub CJK](docs/shots/mode-dub-zh.png) |
|:--:|:--:|:--:|
| 🎙️ **Дубляж** · EN→RU | 🗣️ **Закадровый** · EN→ES | 🈶 **Дубляж** · →中文 на кадре |
| ![subtitles](docs/shots/mode-subtitles-ru.png) | ![widescreen](docs/shots/mode-dub-cinema-fr.png) | ![transcript](docs/shots/mode-transcribe-pt.png) |
| 📝 **Субтитры** · язык оригинала | 🎬 **Дубляж** · широкий 16:9 | 🔤 **Транскрипт** · диаризация |

## Что это

**Dub Studio** превращает любой ролик в дубляж на другом языке — **с клонированным тембром спикера, переведёнными субтитрами и локализованным вшитым текстом прямо на кадре**. Закидываешь клип — умный авто-проход делает первый вариант; дальше живой редактор отдаёт под правку **каждый субтитр, голос, блюр-бокс, шрифт и тайтл** с мгновенным превью.

По умолчанию всё работает **локально на твоём компьютере** — без облака, без подписки: ни видео, ни голос никуда не уходят. А если ПК слабый (не тянет локальную Gemma/Higgs) или нужна скорость и качество — тяжёлые части (перевод, vision, озвучку, распознавание) можно **опционально** вынести в облако через **OpenRouter**: каждый движок выбирается отдельно (локально ↔ облако), голоса кастятся автоматически по полу спикера (бета). Ключ хранится локально, всё выключено по умолчанию.

Это **полностью нативный порт**. Ни embeddable-Python, ни torch, ни CUDA-wheel'ов. Весь пайплайн — **Rust + нативные C++/CUDA-движки (GGUF/ONNX)**: один процесс, быстрый старт, низкое потребление VRAM. Модели, движки, CUDA/VC++-рантайм и ffmpeg приложение **скачивает и ставит само** при первом запуске. **Приложение создано и проверено под видеокарту NVIDIA**: озвучка, перевод и vision локально идут на CUDA, а субтитры вжигаются в видео через NVENC. Сепарация, диаризация и распознавание могут работать на CPU, а тяжёлые стадии можно вынести в OpenRouter, но машина без NVIDIA — непроверенная конфигурация, см. ниже *Что где работает*.

## Для ИИ-агентов

Пока Dub Studio открыта, она отдаёт MCP-сервер по адресу `http://127.0.0.1:8793/mcp`: агент вроде Claude Code, Claude Desktop, Cursor или Codex делает всё, что делает окно, тем же кодом — создаёт проекты из видеофайлов, анализирует их, правит перевод, тайминги и спикеров по строкам, раздаёт голоса, настраивает стиль субтитров, добавляет титры и зоны размытия, рендерит, экспортирует то же видео на другие языки, пишет SRT и TXT и сохраняет результат в папку. В настройках, раздел **Агент (MCP)**, видно, подключён ли агент, и что вставить в клиент.

Получив этот репозиторий, агент может сам всё поставить и работать со студией:

1. Установить студию из [последнего релиза](https://github.com/timoncool/dub-studio/releases/latest) и запустить её.
2. Подключиться к её MCP-серверу:
   ```bash
   claude mcp add --transport http dub-studio http://127.0.0.1:8793/mcp
   ```
   Другие клиенты: `{ "mcpServers": { "dub-studio": { "type": "streamable-http", "url": "http://127.0.0.1:8793/mcp" } } }`
3. Прочитать скилл, который отдаёт сервер (ресурс `studio://skill`, промпт `studio`), — тот же текст, что [docs/mcp-skill.md](docs/mcp-skill.md): все инструменты, базовые правила и пошаговые рецепты, — и начать с инструмента `studio_status`.

[llms.txt](llms.txt) говорит то же для инструментов, которые ищут этот файл. Чтобы скилл был в Claude Code постоянно, сохраните [docs/mcp-skill.md](docs/mcp-skill.md) как `~/.claude/skills/dub-studio/SKILL.md`. Подключиться могут только агенты этого компьютера и собственное окно студии.

## Пять режимов, переключаемых на лету

| Режим | Что делает |
|-------|------------|
| 🎙️ **Дубляж** | Полная переозвучка на целевой язык с **клоном оригинального тембра** — авто-каст по спикерам или свой голос |
| 🗣️ **Закадровый** | Перевод **поверх приглушённого оригинала** — исходник слышно снизу; баланс регулируется |
| 📝 **Субтитры** | Субтитры **на языке оригинала**, оригинальный звук сохранён — без дубляжа и перевода |
| ✨ **Шуточный ремикс** | Задай тему («как пират», «как новости») → модель **переписывает весь скрипт** и переозвучивает |
| 🎬 **Транскрипт** | Чистый **диаризованный транскрипт** с раскладкой по спикерам, караоке-плей, создание голосов в один клик, экспорт `.srt`/`.txt` |

Загрузил ролик один раз — и отправляешь в любой режим прямо в редакторе.

## Возможности

- **Клонирование голоса** — оригинальный тембр клонируется и говорит на новом языке: клонируют **Higgs Audio v3** (по умолчанию), **Qwen3-TTS**, **Fish Audio Drama 3** и **Audio8 TTS**, **Supertonic 3** говорит своими голосами, в облаке — **OpenRouter** и **Google Gemini**. Каждый говорящий клонируется отдельно или берёт голос из библиотеки.
- **Спикеры и голоса** — каждый говорящий в одной строке с определённым полом: создать голос из этого спикера, выбрать голос библиотеки или оставить клон из видео, прослушать, или **Подобрать по полу** сразу для всех.
- **Библиотека голосов** — облачный каталог из 1600 голосов с именем, полом, возрастом, языком, описанием и длительностью: фильтры, поиск, прослушивание, скачивание выбранных или всех показанных; импорт своих голосов (WAV, MP3, FLAC, M4A, OGG или .zip).
- **Масштаб интерфейса** — всё окно от 90 до 150 % (Настройки → Интерфейс, Ctrl + плюс / минус / 0).
- **Диаризация спикеров** — кто и когда говорит (NVIDIA **Nemotron 3 Diarization**, до 8 голосов), разный голос на каждого.
- **Кастинг персонажей (бета)** — персонаж это **связка «лицо + голос»**. Приложение собирает лица по всему видео, узнаёт одного и того же человека и **привязывает его к спикеру по со-встречаемости** реплик (кто в кадре крупным планом — получает голос, фоновый слушатель — нет); автоматически подбирает самый чёткий кадр-аватар и **сохраняет профиль кастинга на весь сериал** — назначил голоса и описания один раз, на **новой серии всё применяется само**. Тумблер **«Реальные лица / Мультфильм·аниме»** переключает распознавание лиц под тип контента.
- **Выбор ASR-движка** — **Parakeet-TDT v3** (по умолчанию), **Parakeet Ultra** или **CrisperWhisper 2.0 turbo** (99 языков, время слов), на видеокарте или процессоре; в режиме «Авто» язык определяет VoxLingua107.
- **Импорт готовых субтитров** — загрузи свой `.srt`/`.ass` как готовый транскрипт: текст и тайминг берутся прямо из файла вместо авто-распознавания (спикеров всё равно раздаёт диаризация). Галочка **«субтитры уже на языке перевода»** пропускает и перевод — англ. ролик + твои русские сабы → русский дубляж напрямую из них, без ASR и без MT.
- **Мультиязычный экспорт** — стрелка **▾** у кнопки «Экспорт» отправляет одно видео сразу на несколько языков; каждый наследует все правки (раскладку субтитров, стили, блюр-боксы, клон голоса) — меняются только перевод и озвучка.
- **Сохранение и открытие проектов** — автосейв, список недавних проектов на старте, возврат к незаконченному в один клик.
- **Поиск в списках голосов и языков** — печатаешь часть имени, список сотен голосов или 100+ языков сужается; языки ищутся и по названию на языке интерфейса.
- **Композируемый пайплайн** — независимые тумблеры на входе: аудио (оригинал / дубляж / закадровый / транскрипт) × субтитры (нет / оригинал / перевод) × вжигать на видео × шуточный ремикс. Любые сочетания — дубляж без субтитров, перевод субтитров без дубляжа, шуточный дубляж своими голосами — в пакете и в редакторе тоже.
- **Локализация вшитого текста** — OCR детектит текст на кадре (**PP-OCR** ONNX), **блюрит оригинал** и печатает поверх локализованный титр в подобранном стиле — фича, которой нет ни у одного другого инструмента.
- **Перевод + vision-анализ стиля** — весь транскрипт переводится локально через **Gemma-4 12B** (GGUF, llama.cpp); vision-проход разбирает раскладку кадра: стиль субтитров, тайтлы, бренды, зоны текста.
- **SOTA вокал-сепарация** — **Mel-Band Roformer** (нативный BSRoformer.cpp на CUDA) отделяет голос от музыки: фон **сохраняется**, клон цепляется за чистую речь.
- **26 пресетов субтитров** — karaoke / word-by-word / hormozi / neon и другие, отрисованные **на твоём кадре** (WYSIWYG, JASSUB поверх того же `.ass`, что уходит в ffmpeg-burn).
- **Караоке-транскрипт** — воспроизводишь видео, а в транскрипте подсвечивается текущая строка и текущее **слово**.
- **Живой редактор** — правь транскрипт, голоса, стиль субтитров, блюр-боксы, тайтлы; **превью ~0.17 с/кадр**, каждая правка видна сразу.
- **Умный ре-ген** — при экспорте пересчитываются **только правленые сегменты**, а не весь ролик.
- **Свои реплики** — добавляй в транскрипт собственные фразы; каждая озвучивается склонированным голосом спикера и попадает в субтитры.
- **Пакетная обработка** — очередь файлов, все одними настройками, прогресс по каждому.
- **Сравнение до/после** — оригинал и дубляж бок о бок.
- **100+ языков** — дубляж на любой крупный язык (испанский, китайский, японский, арабский, хинди и другие), авто-детект языка источника.
- **Любые видео-форматы** — MP4, MOV, MKV, WEBM, AVI и другие (декод через ffmpeg).
- **Установка в одну кнопку + авто-обновление** — модели, движки, CUDA/VC++-рантайм и ffmpeg тянутся при первом запуске; приложение обновляет себя само.
- **Устойчивая докачка** — большие модели (10 ГБ+) при обрыве связи докачиваются с места, а не заново.
- **Считай где хочешь** — сепарация, диаризация и распознавание по отдельности переключаются между **GPU и CPU**, а распознавание, перевод, vision и озвучку можно вынести в **OpenRouter**. Таблица *Что где работает* ниже показывает, что реально может использовать каждая стадия.
- **Настройка под железо** — у каждого движка несколько квантов (TTS Q8/Q6/Q4, перевод Q4…Q8, сепарация Q8/Q5/Q4) — переключаются в настройках; лимиты prefill-батча и длины реф-клипа под 8–12 ГБ GPU и 32 ГБ RAM; на карте 8 ГБ и меньше сервер перевода сам раскладывает слои под свободную память.
- **Всё приложение на вашем языке** — прогресс, ошибки, установка, кастинг и отчёты для агента приходят на любом из шести языков окна.
- **Голоса Google Gemini** — Gemini TTS рядом с локальным движком и OpenRouter, свой ключ и живой список моделей; **Batch** вдвое дешевле, а остановленный рендер подхватывает тот же оплаченный батч.
- **Число спикеров** — авто или от 1 до 8 человек; голоса сопоставляются по всей длинной записи, а распознаётся она окнами примерно по 90 секунд.
- **Выравнивание громкости** — переключатель, по умолчанию включён: фразы на одном уровне, дубляж на -14 LUFS с потолком -1 dBTP; выключен — микс остаётся как есть.
- **Полностью портативная** — ничего не пишется в профиль пользователя; удалил папку — не осталось следа.

## Скриншоты

Главный экран — пять режимов, превью выбранного видео, выбор языков, любые видео-форматы:

![Главный экран Dub Studio](docs/screenshot-home.png)

Режим «Транскрипт» — диаризованный транскрипт с раскладкой по спикерам, караоке-плеем и созданием голосов из каждого спикера в один клик:

![Режим транскрипции Dub Studio](docs/screenshot-transcribe.png)

## Требования

- **ОС:** Windows 10 / 11 (x64); Linux x86-64 — экспериментальная сборка (см. *Linux (экспериментально)*)
- **GPU:** NVIDIA от 8 ГБ VRAM (есть пресеты для 8, 12, 16, 24 и 32 ГБ) и свежий драйвер. Локальные озвучка (Higgs Audio), перевод и vision (Gemma) идут на CUDA, а субтитры вжигаются через NVENC. Без NVIDIA могут работать только стадии, которые в таблице *Что где работает* отмечены для CPU или облака, и такая конфигурация не проверялась
- **WebView2** — предустановлен в Windows 11; в Windows 10 его скачивает установщик (если не вышло — см. *Решение проблем*)
- **Диск:** ~15 ГБ на модели по умолчанию, движки и рантайм (тянутся при первом запуске) + место под проекты; альтернативные кванты и модели Whisper — сверх этого

На машине с NVIDIA вручную ставится только свежий **[драйвер NVIDIA](https://www.nvidia.com/Download/index.aspx)**. Всё остальное — модели (Higgs Audio v3, Gemma-4 12B + vision, Parakeet-TDT, Nemotron 3 Diarization, Mel-Band Roformer), движки, CUDA-рантайм и ffmpeg — приложение скачивает кнопкой при первом запуске.

## Быстрый старт

1. **Скачай** портативную сборку из [Releases](https://github.com/timoncool/dub-studio/releases) и распакуй в любую папку (или поставь через `-setup.exe`).
2. **Запусти** `Dub Studio.exe`.
3. В панели **«Первый запуск»** нажми **«Скачать всё»** — приложение тянет модели, движки и рантайм (~15 ГБ, один раз). Нет драйвера NVIDIA — кнопка откроет сайт.
4. **Закинь видео**, выбери язык перевода → авто-проход делает первый вариант. Дальше правишь всё в редакторе и жмёшь **«Экспорт»**.

> Всё качается и хранится **внутри папки приложения**. Модели, кэши и проекты никуда больше не попадают.

Что и когда менялось — в [CHANGELOG.md](CHANGELOG.md), а кнопка с искрами вверху приложения показывает то же самое. Правила для контрибьюторов и кодинг-агентов: [AGENTS.md](AGENTS.md).

## Всё, что скачивает приложение

Панель «Первый запуск» тянет всё это одной кнопкой. За прокси или там, где закрыт Hugging Face, задай прокси в Настройках → **Сеть**: как в Windows, свой (HTTP, HTTPS, SOCKS5 или SOCKS4; запись продавца `host:port:логин:пароль` подходит как есть) или без прокси. Через него идут закачка моделей, облако и обновления приложения. Прямые файлы можно скачать и самому: положи их туда, что указано в последней колонке, считая от папки приложения (той, где лежит `models\`), и нажми **«Импорт из папки»**; компоненты-архивы (`.zip`, `.whl`) приложение качает само.

Файл на указанном месте считается установленным, если его размер в точности совпадает с указанным; каждая закачка сверяется с закреплённым SHA-256 файла до того, как файл пойдёт в дело, а уже лежащий файл перед пропуском проверяется так же. Кнопка **«Импорт из папки»** (в панели «Первый запуск» и в настройках моделей) ищет файлы компонента по имени и точному размеру в выбранной папке и ставит их на место жёсткой ссылкой или копией. Компоненты из zip и wheel (движки, рантаймы) не импортируются и считаются установленными, только если их скачало само приложение: рядом с распакованными файлами оно хранит запись о проверенном архиве. Размеры и хэши взяты из собственного манифеста приложения, `crates/dub-server/src/setup.rs`, и таблица сверяется с ним.

Рантайм Visual C++ и модели PP-OCR идут в комплекте релиза и не скачиваются; драйвер NVIDIA ставится отдельно.

<!-- downloads:start -->
| Компонент | Нужен | Файлы (прямые ссылки) | Размер | Куда положить |
|---|---|---|---|---|
| Higgs Audio v3 Q8_0 | обязателен | [q8_0.gguf](https://huggingface.co/drbaph/Higgs-Audio-v3-Studio/resolve/c6e9db5a2062c15accc1b9bfa54d927bbdb124dc/models/higgs-q8_0/q8_0.gguf) → `models\higgs-q8_0\q8_0.gguf`<br>[config.json](https://huggingface.co/drbaph/Higgs-Audio-v3-Studio/resolve/c6e9db5a2062c15accc1b9bfa54d927bbdb124dc/models/higgs-q8_0/config.json) → `models\higgs-q8_0\config.json`<br>[chat_template.jinja](https://huggingface.co/drbaph/Higgs-Audio-v3-Studio/resolve/c6e9db5a2062c15accc1b9bfa54d927bbdb124dc/models/higgs-q8_0/chat_template.jinja) → `models\higgs-q8_0\chat_template.jinja`<br>[tokenizer.json](https://huggingface.co/drbaph/Higgs-Audio-v3-Studio/resolve/c6e9db5a2062c15accc1b9bfa54d927bbdb124dc/models/higgs-q8_0/tokenizer.json) → `models\higgs-q8_0\tokenizer.json`<br>[tokenizer_config.json](https://huggingface.co/drbaph/Higgs-Audio-v3-Studio/resolve/c6e9db5a2062c15accc1b9bfa54d927bbdb124dc/models/higgs-q8_0/tokenizer_config.json) → `models\higgs-q8_0\tokenizer_config.json`<br>[higgs_audio_v2_tokenizer_config.json](https://huggingface.co/drbaph/Higgs-Audio-v3-Studio/resolve/c6e9db5a2062c15accc1b9bfa54d927bbdb124dc/models/higgs-q8_0/higgs_audio_v2_tokenizer_config.json) → `models\higgs-q8_0\higgs_audio_v2_tokenizer_config.json` | 5.5 GB | как есть, по пути после стрелки |
| audio.cpp server (Higgs, CrisperWhisper, Parakeet, Supertonic, Audio8, Nemotron) | обязателен | [audiocpp-server-win-cuda13-x64.zip](https://github.com/timoncool/audio.cpp/releases/download/server-31cb1a4a/audiocpp-server-win-cuda13-x64.zip) | 138 MB | распаковать файлы без подпапок в `tools\audiocpp\` |
| Gemma-4 12B QAT q4_0 + vision | обязателен | [gemma-4-12b-it-qat-q4_0.gguf](https://huggingface.co/google/gemma-4-12b-it-qat-q4_0-gguf/resolve/2b318d6ebebf093f50ca4376e858325f10703358/gemma-4-12b-it-qat-q4_0.gguf) → `models\mt\gemma-4-12b-it-qat-q4_0.gguf`<br>[mmproj-gemma-4-12b-it-qat-q4_0.gguf](https://huggingface.co/google/gemma-4-12b-it-qat-q4_0-gguf/resolve/2b318d6ebebf093f50ca4376e858325f10703358/mmproj-gemma-4-12b-it-qat-q4_0.gguf) → `models\mt\mmproj-gemma-4-12b-it-qat-q4_0.gguf` | 7.2 GB | как есть, по пути после стрелки |
| Gemma-4 12B Q5_K_M + vision | по желанию | [gemma-4-12b-it-Q5_K_M.gguf](https://huggingface.co/unsloth/gemma-4-12b-it-GGUF/resolve/d997c805aafe035a8024f961c6e1afd6b30d79a5/gemma-4-12b-it-Q5_K_M.gguf) → `models\mt-q5_0\gemma-4-12b-it-Q5_K_M.gguf`<br>[mmproj-F16.gguf](https://huggingface.co/unsloth/gemma-4-12b-it-GGUF/resolve/d997c805aafe035a8024f961c6e1afd6b30d79a5/mmproj-F16.gguf) → `models\mt-q5_0\mmproj-F16.gguf` | 8.6 GB | как есть, по пути после стрелки |
| Gemma-4 12B Q6_K + vision | по желанию | [gemma-4-12b-it-Q6_K.gguf](https://huggingface.co/unsloth/gemma-4-12b-it-GGUF/resolve/d997c805aafe035a8024f961c6e1afd6b30d79a5/gemma-4-12b-it-Q6_K.gguf) → `models\mt-q6_k\gemma-4-12b-it-Q6_K.gguf`<br>[mmproj-F16.gguf](https://huggingface.co/unsloth/gemma-4-12b-it-GGUF/resolve/d997c805aafe035a8024f961c6e1afd6b30d79a5/mmproj-F16.gguf) → `models\mt-q6_k\mmproj-F16.gguf` | 10.0 GB | как есть, по пути после стрелки |
| Gemma-4 12B Q8_0 + vision | по желанию | [gemma-4-12b-it-Q8_0.gguf](https://huggingface.co/unsloth/gemma-4-12b-it-GGUF/resolve/d997c805aafe035a8024f961c6e1afd6b30d79a5/gemma-4-12b-it-Q8_0.gguf) → `models\mt-q8_0\gemma-4-12b-it-Q8_0.gguf`<br>[mmproj-F16.gguf](https://huggingface.co/unsloth/gemma-4-12b-it-GGUF/resolve/d997c805aafe035a8024f961c6e1afd6b30d79a5/mmproj-F16.gguf) → `models\mt-q8_0\mmproj-F16.gguf` | 12.8 GB | как есть, по пути после стрелки |
| Parakeet-TDT 0.6B v3 Q8_0 (transcribe.cpp) | обязателен | [parakeet-tdt-0.6b-v3-Q8_0.gguf](https://huggingface.co/handy-computer/parakeet-tdt-0.6b-v3-gguf/resolve/d8d8c32cb2017c57e5307767343e97870f8a7f53/parakeet-tdt-0.6b-v3-Q8_0.gguf) → `models\asr-gguf-parakeet-v3\parakeet-tdt-0.6b-v3-Q8_0.gguf` | 740 MB | как есть, по пути после стрелки |
| transcribe.cpp engine (CUDA) | обязателен | [transcribe-windows-cuda13-x64.zip](https://github.com/timoncool/transcribe.cpp/releases/download/engine-0.2.1/transcribe-windows-cuda13-x64.zip) | 131 MB | распаковать файлы без подпапок в `models\transcribe-engine\` |
| transcribe.cpp engine (CPU) | по желанию | [transcribe-windows-cpu-x64.zip](https://github.com/timoncool/transcribe.cpp/releases/download/engine-0.2.1/transcribe-windows-cpu-x64.zip) | 5 MB | распаковать файлы без подпапок в `models\transcribe-engine-cpu\` |
| transcribe.cpp engine (CUDA 12) | по желанию | [transcribe-windows-cuda12-x64.zip](https://github.com/timoncool/transcribe.cpp/releases/download/engine-0.2.1/transcribe-windows-cuda12-x64.zip) | 159 MB | распаковать файлы без подпапок в `models\transcribe-engine-cuda12\` |
| transcribe.cpp engine (Vulkan) | по желанию | [transcribe-windows-vulkan-x64.zip](https://github.com/timoncool/transcribe.cpp/releases/download/engine-0.2.1/transcribe-windows-vulkan-x64.zip) | 19 MB | распаковать файлы без подпапок в `models\transcribe-engine-vulkan\` |
| Higgs Audio v3 Q6_K | по желанию | [q6_k.gguf](https://huggingface.co/drbaph/Higgs-Audio-v3-Studio/resolve/c6e9db5a2062c15accc1b9bfa54d927bbdb124dc/models/higgs-q6_k/q6_k.gguf) → `models\higgs-q6_k\q6_k.gguf`<br>[config.json](https://huggingface.co/drbaph/Higgs-Audio-v3-Studio/resolve/c6e9db5a2062c15accc1b9bfa54d927bbdb124dc/models/higgs-q6_k/config.json) → `models\higgs-q6_k\config.json`<br>[chat_template.jinja](https://huggingface.co/drbaph/Higgs-Audio-v3-Studio/resolve/c6e9db5a2062c15accc1b9bfa54d927bbdb124dc/models/higgs-q6_k/chat_template.jinja) → `models\higgs-q6_k\chat_template.jinja`<br>[tokenizer.json](https://huggingface.co/drbaph/Higgs-Audio-v3-Studio/resolve/c6e9db5a2062c15accc1b9bfa54d927bbdb124dc/models/higgs-q6_k/tokenizer.json) → `models\higgs-q6_k\tokenizer.json`<br>[tokenizer_config.json](https://huggingface.co/drbaph/Higgs-Audio-v3-Studio/resolve/c6e9db5a2062c15accc1b9bfa54d927bbdb124dc/models/higgs-q6_k/tokenizer_config.json) → `models\higgs-q6_k\tokenizer_config.json`<br>[higgs_audio_v2_tokenizer_config.json](https://huggingface.co/drbaph/Higgs-Audio-v3-Studio/resolve/c6e9db5a2062c15accc1b9bfa54d927bbdb124dc/models/higgs-q6_k/higgs_audio_v2_tokenizer_config.json) → `models\higgs-q6_k\higgs_audio_v2_tokenizer_config.json` | 5.0 GB | как есть, по пути после стрелки |
| Higgs Audio v3 Q4_K_M | по желанию | [q4_k_m.gguf](https://huggingface.co/drbaph/Higgs-Audio-v3-Studio/resolve/c6e9db5a2062c15accc1b9bfa54d927bbdb124dc/models/higgs-q4_k_m/q4_k_m.gguf) → `models\higgs-q4_k_m\q4_k_m.gguf`<br>[config.json](https://huggingface.co/drbaph/Higgs-Audio-v3-Studio/resolve/c6e9db5a2062c15accc1b9bfa54d927bbdb124dc/models/higgs-q4_k_m/config.json) → `models\higgs-q4_k_m\config.json`<br>[chat_template.jinja](https://huggingface.co/drbaph/Higgs-Audio-v3-Studio/resolve/c6e9db5a2062c15accc1b9bfa54d927bbdb124dc/models/higgs-q4_k_m/chat_template.jinja) → `models\higgs-q4_k_m\chat_template.jinja`<br>[tokenizer.json](https://huggingface.co/drbaph/Higgs-Audio-v3-Studio/resolve/c6e9db5a2062c15accc1b9bfa54d927bbdb124dc/models/higgs-q4_k_m/tokenizer.json) → `models\higgs-q4_k_m\tokenizer.json`<br>[tokenizer_config.json](https://huggingface.co/drbaph/Higgs-Audio-v3-Studio/resolve/c6e9db5a2062c15accc1b9bfa54d927bbdb124dc/models/higgs-q4_k_m/tokenizer_config.json) → `models\higgs-q4_k_m\tokenizer_config.json`<br>[higgs_audio_v2_tokenizer_config.json](https://huggingface.co/drbaph/Higgs-Audio-v3-Studio/resolve/c6e9db5a2062c15accc1b9bfa54d927bbdb124dc/models/higgs-q4_k_m/higgs_audio_v2_tokenizer_config.json) → `models\higgs-q4_k_m\higgs_audio_v2_tokenizer_config.json` | 4.1 GB | как есть, по пути после стрелки |
| Fish Audio Drama 3 Q4 + drama_engine (24 GB+ GPU) | по желанию | [.gitattributes](https://huggingface.co/apiplant/drama-q4/resolve/1fce9bd21d46a0311294aebfad19f994df90902f/.gitattributes) → `models\drama3\.gitattributes`<br>[LICENSE](https://huggingface.co/apiplant/drama-q4/resolve/1fce9bd21d46a0311294aebfad19f994df90902f/LICENSE) → `models\drama3\LICENSE`<br>[NOTICE](https://huggingface.co/apiplant/drama-q4/resolve/1fce9bd21d46a0311294aebfad19f994df90902f/NOTICE) → `models\drama3\NOTICE`<br>[README.md](https://huggingface.co/apiplant/drama-q4/resolve/1fce9bd21d46a0311294aebfad19f994df90902f/README.md) → `models\drama3\README.md`<br>[codec.safetensors](https://huggingface.co/apiplant/drama-q4/resolve/1fce9bd21d46a0311294aebfad19f994df90902f/codec.safetensors) → `models\drama3\codec.safetensors`<br>[drama.json](https://huggingface.co/apiplant/drama-q4/resolve/1fce9bd21d46a0311294aebfad19f994df90902f/drama.json) → `models\drama3\drama.json`<br>[globals.safetensors](https://huggingface.co/apiplant/drama-q4/resolve/1fce9bd21d46a0311294aebfad19f994df90902f/globals.safetensors) → `models\drama3\globals.safetensors`<br>[layer00.safetensors](https://huggingface.co/apiplant/drama-q4/resolve/1fce9bd21d46a0311294aebfad19f994df90902f/layer00.safetensors) → `models\drama3\layer00.safetensors`<br>[layer01.safetensors](https://huggingface.co/apiplant/drama-q4/resolve/1fce9bd21d46a0311294aebfad19f994df90902f/layer01.safetensors) → `models\drama3\layer01.safetensors`<br>[layer02.safetensors](https://huggingface.co/apiplant/drama-q4/resolve/1fce9bd21d46a0311294aebfad19f994df90902f/layer02.safetensors) → `models\drama3\layer02.safetensors`<br>[layer03.safetensors](https://huggingface.co/apiplant/drama-q4/resolve/1fce9bd21d46a0311294aebfad19f994df90902f/layer03.safetensors) → `models\drama3\layer03.safetensors`<br>[layer04.safetensors](https://huggingface.co/apiplant/drama-q4/resolve/1fce9bd21d46a0311294aebfad19f994df90902f/layer04.safetensors) → `models\drama3\layer04.safetensors`<br>[layer05.safetensors](https://huggingface.co/apiplant/drama-q4/resolve/1fce9bd21d46a0311294aebfad19f994df90902f/layer05.safetensors) → `models\drama3\layer05.safetensors`<br>[layer06.safetensors](https://huggingface.co/apiplant/drama-q4/resolve/1fce9bd21d46a0311294aebfad19f994df90902f/layer06.safetensors) → `models\drama3\layer06.safetensors`<br>[layer07.safetensors](https://huggingface.co/apiplant/drama-q4/resolve/1fce9bd21d46a0311294aebfad19f994df90902f/layer07.safetensors) → `models\drama3\layer07.safetensors`<br>[layer08.safetensors](https://huggingface.co/apiplant/drama-q4/resolve/1fce9bd21d46a0311294aebfad19f994df90902f/layer08.safetensors) → `models\drama3\layer08.safetensors`<br>[layer09.safetensors](https://huggingface.co/apiplant/drama-q4/resolve/1fce9bd21d46a0311294aebfad19f994df90902f/layer09.safetensors) → `models\drama3\layer09.safetensors`<br>[layer10.safetensors](https://huggingface.co/apiplant/drama-q4/resolve/1fce9bd21d46a0311294aebfad19f994df90902f/layer10.safetensors) → `models\drama3\layer10.safetensors`<br>[layer11.safetensors](https://huggingface.co/apiplant/drama-q4/resolve/1fce9bd21d46a0311294aebfad19f994df90902f/layer11.safetensors) → `models\drama3\layer11.safetensors`<br>[layer12.safetensors](https://huggingface.co/apiplant/drama-q4/resolve/1fce9bd21d46a0311294aebfad19f994df90902f/layer12.safetensors) → `models\drama3\layer12.safetensors`<br>[layer13.safetensors](https://huggingface.co/apiplant/drama-q4/resolve/1fce9bd21d46a0311294aebfad19f994df90902f/layer13.safetensors) → `models\drama3\layer13.safetensors`<br>[layer14.safetensors](https://huggingface.co/apiplant/drama-q4/resolve/1fce9bd21d46a0311294aebfad19f994df90902f/layer14.safetensors) → `models\drama3\layer14.safetensors`<br>[layer15.safetensors](https://huggingface.co/apiplant/drama-q4/resolve/1fce9bd21d46a0311294aebfad19f994df90902f/layer15.safetensors) → `models\drama3\layer15.safetensors`<br>[layer16.safetensors](https://huggingface.co/apiplant/drama-q4/resolve/1fce9bd21d46a0311294aebfad19f994df90902f/layer16.safetensors) → `models\drama3\layer16.safetensors`<br>[layer17.safetensors](https://huggingface.co/apiplant/drama-q4/resolve/1fce9bd21d46a0311294aebfad19f994df90902f/layer17.safetensors) → `models\drama3\layer17.safetensors`<br>[layer18.safetensors](https://huggingface.co/apiplant/drama-q4/resolve/1fce9bd21d46a0311294aebfad19f994df90902f/layer18.safetensors) → `models\drama3\layer18.safetensors`<br>[layer19.safetensors](https://huggingface.co/apiplant/drama-q4/resolve/1fce9bd21d46a0311294aebfad19f994df90902f/layer19.safetensors) → `models\drama3\layer19.safetensors`<br>[layer20.safetensors](https://huggingface.co/apiplant/drama-q4/resolve/1fce9bd21d46a0311294aebfad19f994df90902f/layer20.safetensors) → `models\drama3\layer20.safetensors`<br>[layer21.safetensors](https://huggingface.co/apiplant/drama-q4/resolve/1fce9bd21d46a0311294aebfad19f994df90902f/layer21.safetensors) → `models\drama3\layer21.safetensors`<br>[layer22.safetensors](https://huggingface.co/apiplant/drama-q4/resolve/1fce9bd21d46a0311294aebfad19f994df90902f/layer22.safetensors) → `models\drama3\layer22.safetensors`<br>[layer23.safetensors](https://huggingface.co/apiplant/drama-q4/resolve/1fce9bd21d46a0311294aebfad19f994df90902f/layer23.safetensors) → `models\drama3\layer23.safetensors`<br>[layer24.safetensors](https://huggingface.co/apiplant/drama-q4/resolve/1fce9bd21d46a0311294aebfad19f994df90902f/layer24.safetensors) → `models\drama3\layer24.safetensors`<br>[layer25.safetensors](https://huggingface.co/apiplant/drama-q4/resolve/1fce9bd21d46a0311294aebfad19f994df90902f/layer25.safetensors) → `models\drama3\layer25.safetensors`<br>[layer26.safetensors](https://huggingface.co/apiplant/drama-q4/resolve/1fce9bd21d46a0311294aebfad19f994df90902f/layer26.safetensors) → `models\drama3\layer26.safetensors`<br>[layer27.safetensors](https://huggingface.co/apiplant/drama-q4/resolve/1fce9bd21d46a0311294aebfad19f994df90902f/layer27.safetensors) → `models\drama3\layer27.safetensors`<br>[layer28.safetensors](https://huggingface.co/apiplant/drama-q4/resolve/1fce9bd21d46a0311294aebfad19f994df90902f/layer28.safetensors) → `models\drama3\layer28.safetensors`<br>[layer29.safetensors](https://huggingface.co/apiplant/drama-q4/resolve/1fce9bd21d46a0311294aebfad19f994df90902f/layer29.safetensors) → `models\drama3\layer29.safetensors`<br>[layer30.safetensors](https://huggingface.co/apiplant/drama-q4/resolve/1fce9bd21d46a0311294aebfad19f994df90902f/layer30.safetensors) → `models\drama3\layer30.safetensors`<br>[layer31.safetensors](https://huggingface.co/apiplant/drama-q4/resolve/1fce9bd21d46a0311294aebfad19f994df90902f/layer31.safetensors) → `models\drama3\layer31.safetensors`<br>[layer32.safetensors](https://huggingface.co/apiplant/drama-q4/resolve/1fce9bd21d46a0311294aebfad19f994df90902f/layer32.safetensors) → `models\drama3\layer32.safetensors`<br>[layer33.safetensors](https://huggingface.co/apiplant/drama-q4/resolve/1fce9bd21d46a0311294aebfad19f994df90902f/layer33.safetensors) → `models\drama3\layer33.safetensors`<br>[layer34.safetensors](https://huggingface.co/apiplant/drama-q4/resolve/1fce9bd21d46a0311294aebfad19f994df90902f/layer34.safetensors) → `models\drama3\layer34.safetensors`<br>[layer35.safetensors](https://huggingface.co/apiplant/drama-q4/resolve/1fce9bd21d46a0311294aebfad19f994df90902f/layer35.safetensors) → `models\drama3\layer35.safetensors`<br>[layer36.safetensors](https://huggingface.co/apiplant/drama-q4/resolve/1fce9bd21d46a0311294aebfad19f994df90902f/layer36.safetensors) → `models\drama3\layer36.safetensors`<br>[layer37.safetensors](https://huggingface.co/apiplant/drama-q4/resolve/1fce9bd21d46a0311294aebfad19f994df90902f/layer37.safetensors) → `models\drama3\layer37.safetensors`<br>[layer38.safetensors](https://huggingface.co/apiplant/drama-q4/resolve/1fce9bd21d46a0311294aebfad19f994df90902f/layer38.safetensors) → `models\drama3\layer38.safetensors`<br>[layer39.safetensors](https://huggingface.co/apiplant/drama-q4/resolve/1fce9bd21d46a0311294aebfad19f994df90902f/layer39.safetensors) → `models\drama3\layer39.safetensors`<br>[tokenizer.json](https://huggingface.co/apiplant/drama-q4/resolve/1fce9bd21d46a0311294aebfad19f994df90902f/tokenizer.json) → `models\drama3\tokenizer.json`<br>[tower.safetensors](https://huggingface.co/apiplant/drama-q4/resolve/1fce9bd21d46a0311294aebfad19f994df90902f/tower.safetensors) → `models\drama3\tower.safetensors`<br>[drama_engine.dll](https://github.com/timoncool/drama-rs/releases/download/engine-0.1.3/drama_engine.dll) → `models\drama-engine\drama_engine.dll` | 23.0 GB | как есть, по пути после стрелки |
| qwen.dll + ggml (Qwen3-TTS engine) | по желанию | [qwen-windows-x64.zip](https://github.com/timoncool/qwentts.cpp/releases/download/engine-0.2.2/qwen-windows-x64.zip) | 4 MB | распаковать файлы без подпапок в `models\qwen3-tts\` |
| Qwen3-TTS 1.7B Q4_K_M | по желанию | [qwen-talker-1.7b-customvoice-Q4_K_M.gguf](https://huggingface.co/Serveurperso/Qwen3-TTS-GGUF/resolve/b7ee2e8c7459c3bea99da23e3d178125a7d1713c/qwen-talker-1.7b-customvoice-Q4_K_M.gguf) → `models\qwen3-tts\qwen-talker-1.7b-customvoice-Q4_K_M.gguf`<br>[qwen-talker-1.7b-base-Q4_K_M.gguf](https://huggingface.co/Serveurperso/Qwen3-TTS-GGUF/resolve/b7ee2e8c7459c3bea99da23e3d178125a7d1713c/qwen-talker-1.7b-base-Q4_K_M.gguf) → `models\qwen3-tts\qwen-talker-1.7b-base-Q4_K_M.gguf` | 2.4 GB | как есть, по пути после стрелки |
| Qwen3-TTS 1.7B Q8_0 | по желанию | [qwen-talker-1.7b-customvoice-Q8_0.gguf](https://huggingface.co/Serveurperso/Qwen3-TTS-GGUF/resolve/b7ee2e8c7459c3bea99da23e3d178125a7d1713c/qwen-talker-1.7b-customvoice-Q8_0.gguf) → `models\qwen3-tts\qwen-talker-1.7b-customvoice-Q8_0.gguf`<br>[qwen-talker-1.7b-base-Q8_0.gguf](https://huggingface.co/Serveurperso/Qwen3-TTS-GGUF/resolve/b7ee2e8c7459c3bea99da23e3d178125a7d1713c/qwen-talker-1.7b-base-Q8_0.gguf) → `models\qwen3-tts\qwen-talker-1.7b-base-Q8_0.gguf` | 4.1 GB | как есть, по пути после стрелки |
| Qwen3-TTS Russian stress | по желанию | [adapter.safetensors](https://huggingface.co/siriusfreak/qwen3-tts-12hz-1.7b-ru-stress-cf/resolve/c16b3af3db3095120efc1ebb73f6522442bcb3b1/lora/adapter.safetensors) → `models\qwen3-tts\qwen-talker-1.7b-base-ru-stress-lora.safetensors` | 35 MB | как есть, по пути после стрелки |
| Supertonic 3 int8 | по желанию | [LICENSE](https://huggingface.co/askurios8/supertonic-3-int8/resolve/95618f5d61cef4923c3b802a332fd603723718f7/LICENSE) → `models\supertonic3\LICENSE`<br>[duration_predictor.onnx](https://huggingface.co/askurios8/supertonic-3-int8/resolve/95618f5d61cef4923c3b802a332fd603723718f7/onnx/duration_predictor.onnx) → `models\supertonic3\onnx\duration_predictor.onnx`<br>[text_encoder.onnx](https://huggingface.co/askurios8/supertonic-3-int8/resolve/95618f5d61cef4923c3b802a332fd603723718f7/onnx/text_encoder.onnx) → `models\supertonic3\onnx\text_encoder.onnx`<br>[vector_estimator.onnx](https://huggingface.co/askurios8/supertonic-3-int8/resolve/95618f5d61cef4923c3b802a332fd603723718f7/onnx/vector_estimator.onnx) → `models\supertonic3\onnx\vector_estimator.onnx`<br>[vocoder.onnx](https://huggingface.co/askurios8/supertonic-3-int8/resolve/95618f5d61cef4923c3b802a332fd603723718f7/onnx/vocoder.onnx) → `models\supertonic3\onnx\vocoder.onnx`<br>[tts.json](https://huggingface.co/askurios8/supertonic-3-int8/resolve/95618f5d61cef4923c3b802a332fd603723718f7/onnx/tts.json) → `models\supertonic3\onnx\tts.json`<br>[unicode_indexer.json](https://huggingface.co/askurios8/supertonic-3-int8/resolve/95618f5d61cef4923c3b802a332fd603723718f7/onnx/unicode_indexer.json) → `models\supertonic3\onnx\unicode_indexer.json`<br>[F1.json](https://huggingface.co/askurios8/supertonic-3-int8/resolve/95618f5d61cef4923c3b802a332fd603723718f7/voice_styles/F1.json) → `models\supertonic3\voice_styles\F1.json`<br>[F2.json](https://huggingface.co/askurios8/supertonic-3-int8/resolve/95618f5d61cef4923c3b802a332fd603723718f7/voice_styles/F2.json) → `models\supertonic3\voice_styles\F2.json`<br>[F3.json](https://huggingface.co/askurios8/supertonic-3-int8/resolve/95618f5d61cef4923c3b802a332fd603723718f7/voice_styles/F3.json) → `models\supertonic3\voice_styles\F3.json`<br>[F4.json](https://huggingface.co/askurios8/supertonic-3-int8/resolve/95618f5d61cef4923c3b802a332fd603723718f7/voice_styles/F4.json) → `models\supertonic3\voice_styles\F4.json`<br>[F5.json](https://huggingface.co/askurios8/supertonic-3-int8/resolve/95618f5d61cef4923c3b802a332fd603723718f7/voice_styles/F5.json) → `models\supertonic3\voice_styles\F5.json`<br>[M1.json](https://huggingface.co/askurios8/supertonic-3-int8/resolve/95618f5d61cef4923c3b802a332fd603723718f7/voice_styles/M1.json) → `models\supertonic3\voice_styles\M1.json`<br>[M2.json](https://huggingface.co/askurios8/supertonic-3-int8/resolve/95618f5d61cef4923c3b802a332fd603723718f7/voice_styles/M2.json) → `models\supertonic3\voice_styles\M2.json`<br>[M3.json](https://huggingface.co/askurios8/supertonic-3-int8/resolve/95618f5d61cef4923c3b802a332fd603723718f7/voice_styles/M3.json) → `models\supertonic3\voice_styles\M3.json`<br>[M4.json](https://huggingface.co/askurios8/supertonic-3-int8/resolve/95618f5d61cef4923c3b802a332fd603723718f7/voice_styles/M4.json) → `models\supertonic3\voice_styles\M4.json`<br>[M5.json](https://huggingface.co/askurios8/supertonic-3-int8/resolve/95618f5d61cef4923c3b802a332fd603723718f7/voice_styles/M5.json) → `models\supertonic3\voice_styles\M5.json` | 108 MB | как есть, по пути после стрелки |
| Audio8 TTS Realistic-Air Q8_0 | по желанию | [Audio8-TTS-Realistic-Air-Q8_0.gguf](https://huggingface.co/Hansda/Audio8-TTS-Realistic-Air-GGUF/resolve/10f8bcf54be8b20b53abaaa1a074a62b34089ab2/Audio8-TTS-Realistic-Air-Q8_0.gguf) → `models\audio8\Audio8-TTS-Realistic-Air-Q8_0.gguf` | 1.5 GB | как есть, по пути после стрелки |
| RUAccent | по желанию | [model.onnx](https://huggingface.co/ruaccent/accentuator/resolve/b78ae5ea1e62beaf138bed1865cd8c3b0b5ca855/nn/nn_accent/model.onnx) → `models\ruaccent\nn\nn_accent\model.onnx`<br>[config.json](https://huggingface.co/ruaccent/accentuator/resolve/b78ae5ea1e62beaf138bed1865cd8c3b0b5ca855/nn/nn_accent/config.json) → `models\ruaccent\nn\nn_accent\config.json`<br>[vocab.txt](https://huggingface.co/ruaccent/accentuator/resolve/b78ae5ea1e62beaf138bed1865cd8c3b0b5ca855/nn/nn_accent/vocab.txt) → `models\ruaccent\nn\nn_accent\vocab.txt`<br>[model.onnx](https://huggingface.co/ruaccent/accentuator/resolve/b78ae5ea1e62beaf138bed1865cd8c3b0b5ca855/nn/nn_omograph/tiny2/model.onnx) → `models\ruaccent\nn\nn_omograph\tiny2\model.onnx`<br>[tokenizer.json](https://huggingface.co/ruaccent/accentuator/resolve/b78ae5ea1e62beaf138bed1865cd8c3b0b5ca855/nn/nn_omograph/tiny2/tokenizer.json) → `models\ruaccent\nn\nn_omograph\tiny2\tokenizer.json`<br>[accents.json.gz](https://huggingface.co/ruaccent/accentuator/resolve/b78ae5ea1e62beaf138bed1865cd8c3b0b5ca855/dictionary/accents.json.gz) → `models\ruaccent\dictionary\accents.json.gz`<br>[omographs.json.gz](https://huggingface.co/ruaccent/accentuator/resolve/b78ae5ea1e62beaf138bed1865cd8c3b0b5ca855/dictionary/omographs.json.gz) → `models\ruaccent\dictionary\omographs.json.gz`<br>[yo_words.json.gz](https://huggingface.co/ruaccent/accentuator/resolve/b78ae5ea1e62beaf138bed1865cd8c3b0b5ca855/dictionary/yo_words.json.gz) → `models\ruaccent\dictionary\yo_words.json.gz`<br>[yo_homographs.json.gz](https://huggingface.co/ruaccent/accentuator/resolve/b78ae5ea1e62beaf138bed1865cd8c3b0b5ca855/dictionary/yo_homographs.json.gz) → `models\ruaccent\dictionary\yo_homographs.json.gz` | 34 MB | как есть, по пути после стрелки |
| RUAccent omograph big_poetry int8 | по желанию | [model.onnx](https://huggingface.co/nerualdreming/ruaccent-omograph-int8/resolve/d5c4eb6864d55cfc24ae45530eb4ef96843efb2b/big_poetry/model.onnx) → `models\ruaccent\nn\nn_omograph\big_poetry\model.onnx`<br>[tokenizer.json](https://huggingface.co/nerualdreming/ruaccent-omograph-int8/resolve/d5c4eb6864d55cfc24ae45530eb4ef96843efb2b/big_poetry/tokenizer.json) → `models\ruaccent\nn\nn_omograph\big_poetry\tokenizer.json` | 182 MB | как есть, по пути после стрелки |
| Parakeet Ultra 0.6B Q8_0 (Moondream, transcribe.cpp) | по желанию | [parakeet-ultra-Q8_0.gguf](https://huggingface.co/handy-computer/parakeet-ultra-gguf/resolve/a1539be1b849ea7463b88343e5277b373d0c4ea9/parakeet-ultra-Q8_0.gguf) → `models\asr-gguf-parakeet-ultra\parakeet-ultra-Q8_0.gguf` | 740 MB | как есть, по пути после стрелки |
| CrisperWhisper 2.0 turbo (audio.cpp) | по желанию | [LICENSE.md](https://huggingface.co/nyralabs/CrisperWhisper2.0_turbo/resolve/de0369c8a68025b7f6e86387b6eb5a3b369787c8/LICENSE.md) → `models\crisperwhisper2-turbo\LICENSE.md`<br>[README.md](https://huggingface.co/nyralabs/CrisperWhisper2.0_turbo/resolve/de0369c8a68025b7f6e86387b6eb5a3b369787c8/README.md) → `models\crisperwhisper2-turbo\README.md`<br>[added_tokens.json](https://huggingface.co/nyralabs/CrisperWhisper2.0_turbo/resolve/de0369c8a68025b7f6e86387b6eb5a3b369787c8/added_tokens.json) → `models\crisperwhisper2-turbo\added_tokens.json`<br>[config.json](https://huggingface.co/nyralabs/CrisperWhisper2.0_turbo/resolve/de0369c8a68025b7f6e86387b6eb5a3b369787c8/config.json) → `models\crisperwhisper2-turbo\config.json`<br>[generation_config.json](https://huggingface.co/nyralabs/CrisperWhisper2.0_turbo/resolve/de0369c8a68025b7f6e86387b6eb5a3b369787c8/generation_config.json) → `models\crisperwhisper2-turbo\generation_config.json`<br>[merges.txt](https://huggingface.co/nyralabs/CrisperWhisper2.0_turbo/resolve/de0369c8a68025b7f6e86387b6eb5a3b369787c8/merges.txt) → `models\crisperwhisper2-turbo\merges.txt`<br>[model.safetensors](https://huggingface.co/nyralabs/CrisperWhisper2.0_turbo/resolve/de0369c8a68025b7f6e86387b6eb5a3b369787c8/model.safetensors) → `models\crisperwhisper2-turbo\model.safetensors`<br>[normalizer.json](https://huggingface.co/nyralabs/CrisperWhisper2.0_turbo/resolve/de0369c8a68025b7f6e86387b6eb5a3b369787c8/normalizer.json) → `models\crisperwhisper2-turbo\normalizer.json`<br>[preprocessor_config.json](https://huggingface.co/nyralabs/CrisperWhisper2.0_turbo/resolve/de0369c8a68025b7f6e86387b6eb5a3b369787c8/preprocessor_config.json) → `models\crisperwhisper2-turbo\preprocessor_config.json`<br>[special_tokens_map.json](https://huggingface.co/nyralabs/CrisperWhisper2.0_turbo/resolve/de0369c8a68025b7f6e86387b6eb5a3b369787c8/special_tokens_map.json) → `models\crisperwhisper2-turbo\special_tokens_map.json`<br>[tokenizer.json](https://huggingface.co/nyralabs/CrisperWhisper2.0_turbo/resolve/de0369c8a68025b7f6e86387b6eb5a3b369787c8/tokenizer.json) → `models\crisperwhisper2-turbo\tokenizer.json`<br>[tokenizer_config.json](https://huggingface.co/nyralabs/CrisperWhisper2.0_turbo/resolve/de0369c8a68025b7f6e86387b6eb5a3b369787c8/tokenizer_config.json) → `models\crisperwhisper2-turbo\tokenizer_config.json`<br>[vocab.json](https://huggingface.co/nyralabs/CrisperWhisper2.0_turbo/resolve/de0369c8a68025b7f6e86387b6eb5a3b369787c8/vocab.json) → `models\crisperwhisper2-turbo\vocab.json` | 1.6 GB | как есть, по пути после стрелки |
| DPDFNet noise reduction | рекомендуется | [dpdfnet2_48khz_hr.onnx](https://huggingface.co/Ceva-IP/DPDFNet/resolve/dd6818d00f50c836fed43a6243ebe49116de5964/onnx/dpdfnet2_48khz_hr.onnx) → `models\dpdfnet\dpdfnet2_48khz_hr.onnx` | 10 MB | как есть, по пути после стрелки |
| Silero VAD v6.2 | рекомендуется | [silero-vad-v6.2-F32.gguf](https://huggingface.co/handy-computer/silero-vad-v6.2-gguf/resolve/a9b2d61c20ae4ddf3644edb34969e8185a485448/silero-vad-v6.2-F32.gguf) → `models\silero-vad\silero-vad-v6.2-F32.gguf` | 1 MB | как есть, по пути после стрелки |
| VoxLingua107 language id (transcribe.cpp) | по желанию | [lang-id-voxlingua107-ecapa-Q8_0.gguf](https://huggingface.co/handy-computer/lang-id-voxlingua107-ecapa-gguf/resolve/e59f0f3847e77723b7d58447ef9456fa0c7e9436/lang-id-voxlingua107-ecapa-Q8_0.gguf) → `models\langid-voxlingua107\lang-id-voxlingua107-ecapa-Q8_0.gguf` | 27 MB | как есть, по пути после стрелки |
| Nemotron 3 Diarization | рекомендуется | [nemotron3_diar_v3.onnx](https://huggingface.co/altunenes/parakeet-rs/resolve/4d2a8bc71f5c896ec40faa59732e6716295edaf2/nemotron-3-diarization/nemotron3_diar_v3.onnx) → `models\nemotron-diar\nemotron3_diar_v3.onnx`<br>[LICENSE](https://huggingface.co/altunenes/parakeet-rs/resolve/4d2a8bc71f5c896ec40faa59732e6716295edaf2/nemotron-3-diarization/LICENSE) → `models\nemotron-diar\LICENSE` | 401 MB | как есть, по пути после стрелки |
| Mel-Band Roformer voc_fv6 Q8_0 | рекомендуется | [voc_fv6-Q8_0.gguf](https://huggingface.co/chenmozhijin/BSRoformer-GGUF/resolve/df802a6773d25ba6ef785ff619daa3e510503168/GaboxR67/MelBandRoformers/melbandroformers/vocals/voc_fv6-Q8_0.gguf) → `models\bsroformer\voc_fv6-Q8_0.gguf` | 252 MB | как есть, по пути после стрелки |
| Mel-Band Roformer voc_fv6 Q5_0 | по желанию | [voc_fv6-Q5_0.gguf](https://huggingface.co/chenmozhijin/BSRoformer-GGUF/resolve/df802a6773d25ba6ef785ff619daa3e510503168/GaboxR67/MelBandRoformers/melbandroformers/vocals/voc_fv6-Q5_0.gguf) → `models\bsroformer\voc_fv6-Q5_0.gguf` | 167 MB | как есть, по пути после стрелки |
| Mel-Band Roformer voc_fv6 Q4_0 | по желанию | [voc_fv6-Q4_0.gguf](https://huggingface.co/chenmozhijin/BSRoformer-GGUF/resolve/df802a6773d25ba6ef785ff619daa3e510503168/GaboxR67/MelBandRoformers/melbandroformers/vocals/voc_fv6-Q4_0.gguf) → `models\bsroformer\voc_fv6-Q4_0.gguf` | 139 MB | как есть, по пути после стрелки |
| Модели кастинга (лица и голос) | рекомендуется | [model.onnx](https://huggingface.co/immich-app/buffalo_l/resolve/d09715916a0778919a770c343533641e250b8699/detection/model.onnx) → `models\faces\det_10g.onnx`<br>[LVFace-L_Glint360K.onnx](https://huggingface.co/bytedance-research/LVFace/resolve/b12702ab1f5c721748e054a66dc90e1edd1f0724/LVFace-L_Glint360K/LVFace-L_Glint360K.onnx) → `models\faces\LVFace-L_Glint360K.onnx`<br>[model_feat.onnx](https://huggingface.co/deepghs/ccip_onnx/resolve/eb2acdd29af1703388d3d0c04221add322bc9110/ccip-caformer-24-randaug-pruned/model_feat.onnx) → `models\faces\ccip\model_feat.onnx`<br>[model.onnx](https://huggingface.co/deepghs/anime_face_detection/resolve/784dc4c0bb692351ddcdbe6131a050b17d3025d5/face_detect_v1.4_s/model.onnx) → `models\faces\anime_face\model.onnx`<br>[xseg_1.onnx](https://huggingface.co/facefusion/models-3.1.0/resolve/c9e3a503d8e84e91c5cd89ee2d510fe5e793e570/xseg_1.onnx) → `models\faces\occluder\xseg_1.onnx`<br>[voxceleb_resnet34_LM.onnx](https://huggingface.co/Wespeaker/wespeaker-voxceleb-resnet34-LM/resolve/f0c48c298fd835726c27956a5d617bad7115627e/voxceleb_resnet34_LM.onnx) → `models\faces\wespeaker\voxceleb_resnet34_LM.onnx` | 1.3 GB | как есть, по пути после стрелки |
| BSRoformer.cpp (CUDA) | рекомендуется | [BSRoformer-windows-cuda13-x64.zip](https://github.com/timoncool/BSRoformer.cpp/releases/download/studio-0.1.1/BSRoformer-windows-cuda13-x64.zip) | 119 MB | распаковать файлы без подпапок в `tools\bsroformer\` |
| BSRoformer.cpp (CPU) | по желанию | [BSRoformer-windows-cpu-x64.zip](https://github.com/timoncool/BSRoformer.cpp/releases/download/studio-0.1.1/BSRoformer-windows-cpu-x64.zip) | 3 MB | распаковать файлы без подпапок в `tools\bsroformer-cpu\` |
| BSRoformer.cpp (Vulkan) | по желанию | [BSRoformer-windows-vulkan-x64.zip](https://github.com/timoncool/BSRoformer.cpp/releases/download/studio-0.1.1/BSRoformer-windows-vulkan-x64.zip) | 26 MB | распаковать файлы без подпапок в `tools\bsroformer-vulkan\` |
| llama.cpp server (CUDA) | обязателен | [llama-b12248-bin-win-cuda-13.5-x64.zip](https://github.com/ggml-org/llama.cpp/releases/download/b12248/llama-b12248-bin-win-cuda-13.5-x64.zip) | 171 MB | распаковать файлы без подпапок в `tools\llama\` |
| ONNX Runtime | обязателен | [onnxruntime-win-x64-1.31.1.zip](https://github.com/microsoft/onnxruntime/releases/download/v1.31.1/onnxruntime-win-x64-1.31.1.zip) | 83 MB | распаковать с деревом папок в `models\runtime\` |
| ONNX Runtime GPU (CUDA) | рекомендуется | [onnxruntime-win-x64-gpu_cuda13-1.31.1.zip](https://github.com/microsoft/onnxruntime/releases/download/v1.31.1/onnxruntime-win-x64-gpu_cuda13-1.31.1.zip) | 309 MB | распаковать с деревом папок в `models\runtime\` |
| FFmpeg (static build) | обязателен | [ffmpeg-N-128227-g4811625b5f-win64-gpl.zip](https://github.com/BtbN/FFmpeg-Builds/releases/download/autobuild-2026-10-31-12-59/ffmpeg-N-128227-g4811625b5f-win64-gpl.zip) | 202 MB | взять ffmpeg.exe и ffprobe.exe из архива в `tools\ffmpeg\` |
| yt-dlp + deno | по желанию | [yt-dlp.exe](https://github.com/yt-dlp/yt-dlp/releases/download/2026.10.26/yt-dlp.exe) → `tools\yt-dlp\yt-dlp.exe`<br>[deno-x86_64-pc-windows-msvc.zip](https://github.com/denoland/deno/releases/download/v2.9.8/deno-x86_64-pc-windows-msvc.zip) | 66 MB | как есть, по пути после стрелки<br>распаковать файлы без подпапок в `tools\yt-dlp\` |
| CUDA runtime (cudart, cuBLAS, cuFFT) | обязателен | [nvidia_cuda_runtime-13.4.92-py3-none-win_amd64.whl](https://files.pythonhosted.org/packages/86/00/d5436004268f049214193659ebc36550b5ef3925c3d13b4cc980e13be6f5/nvidia_cuda_runtime-13.4.92-py3-none-win_amd64.whl)<br>[nvidia_cublas-13.8.0.4-py3-none-win_amd64.whl](https://files.pythonhosted.org/packages/a3/df/f1246959833e2c437db8be3e5b477f66b87f8817821ed40de6c7561c9a36/nvidia_cublas-13.8.0.4-py3-none-win_amd64.whl)<br>[libcufft-windows-x86_64-12.4.0.43-archive.zip](https://developer.download.nvidia.com/compute/cuda/redist/libcufft/windows-x86_64/libcufft-windows-x86_64-12.4.0.43-archive.zip) | 586 MB | взять все .dll из архива в `models\higgs-engine\` |
| cuDNN 9 | рекомендуется | [nvidia_cudnn_cu13-9.27.0.42-py3-none-win_amd64.whl](https://files.pythonhosted.org/packages/87/6a/e55ff0ac26a5c6e2b21f41c9d04ad096b4ed6da593fba7e25845c61b0532/nvidia_cudnn_cu13-9.27.0.42-py3-none-win_amd64.whl) | 436 MB | взять все .dll из архива в `models\higgs-engine\` |
<!-- downloads:end -->

## Что где работает

У каждой стадии свой переключатель устройства. *Да* значит, что в коде есть такой путь; таблица ничего не говорит о скорости и покрытии тестами, а пути на CPU медленнее. Облачные пути требуют ключ OpenRouter (Настройки) и по умолчанию выключены.

| Стадия | Движок | GPU NVIDIA | CPU | OpenRouter (облако) |
|---|---|---|---|---|
| Сепарация | Mel-Band Roformer (BSRoformer.cpp) | да (CUDA-сборка) | да (отдельная CPU-сборка, медленнее) | нет |
| Диаризация | Nemotron 3 Diarization (audio.cpp) | да (CUDA 13 или 12.9; Vulkan на других картах) | да | нет |
| Распознавание речи | Parakeet-TDT v3, CrisperWhisper (audio.cpp), Parakeet Ultra (transcribe.cpp) | да | да | да |
| Перевод и vision | Gemma-4 12B (llama.cpp) | да (CUDA-сборка; Vulkan на других картах) | да (медленнее) | да |
| Озвучка и клон голоса | Higgs Audio v3, Supertonic 3, Audio8 (audio.cpp), Qwen3-TTS, Fish Audio Drama 3 | да (Drama 3 — только CUDA) | да (все, кроме Drama 3, медленнее) | да (OpenRouter, Google) |
| Вшитый текст | PP-OCR | нет | да | нет |
| Кастинг (лица и голоса) | SCRFD, LVFace, anime_face, CCIP, WeSpeaker | да (ONNX Runtime CUDA) | да | нет |
| Вжигание субтитров в видео | ffmpeg | да (NVENC) | нет | нет |

Без NVIDIA озвучку, перевод, vision и распознавание можно отправить в облако, а сепарацию и диаризацию — на CPU, но у вжигания нет пути на CPU, поэтому такая машина — непроверенная конфигурация.

## Решение проблем

**Установщик останавливается на WebView2.** Окно приложения работает на Microsoft Edge WebView2, и установщик скачивает его, если в Windows его нет. При закрытом или нестабильном соединении, а также на сборках Windows 10, которые отвергают маленький загрузчик Microsoft (ошибка 0x80040902), скачивание не удаётся. Поставь WebView2 автономным установщиком Microsoft, [Evergreen Standalone x64](https://go.microsoft.com/fwlink/p/?LinkId=2124701), и запусти установщик Dub Studio снова.

**Загрузка зависает или падает.** Большие файлы докачиваются с места обрыва, так что нажми кнопку ещё раз. Если Hugging Face или GitHub для тебя закрыты, задай прокси в Настройках → **Сеть** или скачай прямые файлы из таблицы вручную, положи их туда, что указано в последней колонке, и нажми **«Импорт из папки»**.

**Экспорт падает с `Unrecognized option 'filter_complex_script'`.** Это была ошибка на ffmpeg 8 и новее, исправлена в 3.1.1: обнови приложение. Приложение использует ffmpeg из `tools\ffmpeg`, а если его там нет — принимает тот, что найден в `PATH`. Сообщая об ошибке экспорта, приложи полный вывод ffmpeg из журнала.

**Распознавание падает с `MemcpyToHost` или `Failed to allocate memory`.** На распознавании речи в длинном или большом файле закончилась память GPU (issue #4). Закрой другие программы, использующие GPU, или поставь стадию распознавания на **CPU** в настройках и запусти снова.

**`CUDA execution provider is not enabled` или все реплики у одного спикера.** GPU-библиотек нет или они слишком старые для драйвера. Поставь свежий драйвер NVIDIA, нажми кнопку загрузки CUDA-рантайма, cuDNN и ONNX Runtime GPU в настройках моделей или переключи стадию на CPU.

## Как это работает

`analyze()` — фиксированный первый проход: сепарация → ASR со словными таймингами → диаризация → контекстный перевод + vision (стиль субтитров / тайтлы / бренды) → OCR (раскладка / блюр-боксы). На выходе — редактируемый документ **Project**. Каждая правка это патч Project с превью ~0.17 с/кадр; экспорт пере-прогоняет **только загрязнённые стадии**.

**Стек:** нативная оболочка **Tauri 2 (Rust)** поднимает `dub-server` (axum) внутри того же процесса на `127.0.0.1:8793` (MCP для агентов — `/mcp` на том же порту) и открывает окно на SPA — React 19 + Vite + Tailwind + react-konva поверх JASSUB. Движки: Parakeet-TDT или Whisper (ASR) · Nemotron 3 Diarization (диаризация) · Gemma-4-12B GGUF (перевод + vision, llama.cpp) · Higgs Audio v3 (TTS) · Mel-Band Roformer (сепарация, BSRoformer.cpp) · PP-OCR (ONNX) · ffmpeg/NVENC. **Ни одного Python-процесса в рантайме.**

### Сборка из исходников

```bash
git clone https://github.com/timoncool/dub-studio.git
cd dub-studio

cd frontend && npm install && npm run build && cd ..   # 1) SPA
cargo build --release -p dub-server                     # 2) нативный сервер (axum)
cd desktop && npm install && npx tauri build            # 3) десктоп-оболочка (Tauri)
```

Требуется Node 20+, Rust (MSVC toolchain) и WebView2. Нативные движки пересобирать не нужно — приложение качает готовые.

### Linux (экспериментально)

Сборки для Linux x86-64 (.deb и AppImage) — **экспериментальные**. Они собраны из того же кода с Linux-версиями тех же движков (llama.cpp, ONNX Runtime, BSRoformer.cpp, ffmpeg, сервер audio.cpp, transcribe.cpp, yt-dlp), но автор работает на Windows и на живом Linux-десктопе их не гонял. **Будет круто, если кто-то, кто сидит на Linux, дошлифует их и вольёт правки обратно пулл-реквестом.**

- Локальной озвучке нужна NVIDIA начиная с Turing (GTX 16, RTX 20 и новее), как на Windows. Облачные голоса работают на любой машине.
- Драйвер NVIDIA (580 или новее), `libgomp1` и `libssl3` берутся из системы; модели, движки и CUDA-библиотеки приложение скачивает при первом запуске в `~/.local/share/dub-studio` (`$XDG_DATA_HOME`).
- Собираются локально в WSL/Docker: `scripts/build-linux-docker.sh <out> <models-source>`.

## Анонимная статистика и новости

Приложение спрашивает новости у сервера автора при запуске и потом раз в час. В запросе нет никакого id, поэтому новости приходят при любом выборе ниже: новые встают сверху в «Что нового» или полоской вверху окна, а без сети приложение показывает новости своего релиза.

На экране первого запуска есть галочка **Отправлять анонимную статистику использования**, по умолчанию включена. Тот же переключатель — в Настройках → «Анонимная статистика», рядом с **Что отправляется** (ровно сегодняшний отчёт) и **Новый id установки**. Пока галочка стоит, приложение отправляет отчёт за день через минуту после запуска, раз в шесть часов, через две минуты после работы и при закрытии (более поздний отчёт того же дня заменяет прежний):

- случайный id установки, созданный на этом компьютере, не привязанный к железу или аккаунту; снятие галочки его удаляет;
- приложение и его версию, название и версию ОС, язык окна;
- видеокарту: производитель, класс видеопамяти (до 8, 12, 16, 24+ ГБ) и работает ли CUDA;
- сколько задач (анализ, дубляж, рендер, экспорт, загрузка и остальные) за день завершились, упали или отменены.
- на каких моделях шли этапы (озвучка, распознавание, перевод, анализ кадров, отделение голоса) и сколько задач на них сделано;
- причина сбоя задачи — одной строкой, из которой пути, имена, ссылки и всё в кавычках вырезаются на этом компьютере до отправки; сервер хранит причины 30 дней.

Никогда: видео, транскрипты, переводы, голоса, имена файлов и пути, ничего личного. Сервер хранит страну, которую Cloudflare сообщает для соединения, а не IP-адрес. `DO_NOT_TRACK=1` или `STUDIO_TELEMETRY=0` в окружении выключают статистику полностью: id не создаётся и ничего не считается.

## Другие портативные нейросети

| Проект | Описание |
|--------|----------|
| [Speech Studio](https://github.com/timoncool/speech-studio) | Офлайн-студия: озвучка, клонирование голоса, распознавание речи |
| [ACE-Step Studio](https://github.com/timoncool/ACE-Step-Studio) | AI-студия музыки — песни, вокал, каверы, клипы |
| [YuE2 Studio](https://github.com/timoncool/YuE2-Studio) | Генератор песен с редактируемой партитурой — нативное приложение для Windows, без Python |
| [MiniMax Music3 Studio](https://github.com/timoncool/MiniMax-Music3-Studio) | Нативная локальная/облачная музыкальная студия на MiniMax Music 3 |
| [SuperCaption Qwen3-VL](https://github.com/timoncool/SuperCaption_Qwen3-VL) | Портативное описание изображений |

## Контрибьюторы и форки

**Коллабораторам всегда рады.** Я был бы искренне рад увидеть форки Dub Studio на другие платформы и видеокарты — архитектура это позволяет, у меня просто нет сил заниматься портами самому. Хочешь запустить его на **AMD / Intel GPU, macOS или Linux** — форкай и вперёд, PR приветствуются. Для Linux уже есть экспериментальная сборка (см. *Linux (экспериментально)*): дошлифовать её — самая желанная помощь.

**Дополнительные локализации** тоже приветствуются: сейчас приложение и лендинг на 6 языках — переведи файлы локалей (`frontend/src/locales/` и словарь в `docs/index.html`) и открой PR со своим языком.

## Авторы

- **Nerual Dreming** — [Telegram](https://t.me/nerual_dreming) | [X](https://x.com/nerualdreming) | [neuro-cartel.com](https://neuro-cartel.com) | основатель [ArtGeneration.me](https://artgeneration.me)
- **Нейро-Софт** — [Telegram](https://t.me/neuroport) | портативные нейросети

## Благодарности

- **[Boson AI](https://huggingface.co/bosonai)** — модель Higgs Audio v3, и **[drbaph / Higgs-Audio-v3-Studio](https://huggingface.co/drbaph/Higgs-Audio-v3-Studio)** — GGUF-кванты и нативный движок `audiocpp_engine.dll`.
- **[NVIDIA Parakeet](https://huggingface.co/nvidia/parakeet-tdt-0.6b-v3)** (CC-BY-4.0) — ASR; ONNX-веса из [istupakov/parakeet-tdt-0.6b-v3-onnx](https://huggingface.co/istupakov/parakeet-tdt-0.6b-v3-onnx), рантайм [altunenes/parakeet-rs](https://github.com/altunenes/parakeet-rs).
- **[Parakeet Ultra](https://huggingface.co/moondream/parakeet-ultra)** от **[Moondream](https://huggingface.co/moondream)** на базе parakeet-tdt-0.6b-v3 от NVIDIA (CC-BY-4.0) — опциональный дообученный ASR с меньшим числом ошибок; ONNX-экспорт из [altunenes/parakeet-rs](https://huggingface.co/altunenes/parakeet-rs). int8: [Masterx/parakeet-tdt-0.6b-ultra-onnx](https://huggingface.co/Masterx/parakeet-tdt-0.6b-ultra-onnx).
- **[nyra health / CrisperWhisper](https://huggingface.co/nyralabs/CrisperWhisper2.0_turbo)** — CrisperWhisper 2.0 turbo, дословный Whisper с временем слов; **[VoxLingua107](https://huggingface.co/speechbrain/lang-id-voxlingua107-ecapa)** (SpeechBrain) определяет язык в режиме «Авто».
- **[Supertone / Supertonic 3](https://huggingface.co/Supertone/supertonic-3)**, **[Edge0 / Audio8 TTS Realistic-Air](https://huggingface.co/Edge0/Audio8-TTS-Realistic-Air)**, **[Qwen3-TTS](https://huggingface.co/Qwen)** (с русскими ударениями от [siriusfreak](https://huggingface.co/siriusfreak/qwen3-tts-12hz-1.7b-ru-stress-cf)) и **[Fish Audio Drama 3](https://huggingface.co/fishaudio/drama-3)** — остальные движки озвучки.
- **[WeSpeaker](https://huggingface.co/Wespeaker/wespeaker-voxceleb-resnet34-LM)** (голоса говорящих), **[DPDFNet](https://huggingface.co/Ceva-IP/DPDFNet)** (шумоподавление), **[Silero VAD](https://github.com/snakers4/silero-vad)** (поиск речи) и **[RUAccent](https://huggingface.co/ruaccent/accentuator)** (ударения в русском).
- **[NVIDIA Nemotron 3 Diarization](https://huggingface.co/nvidia/Nemotron-3-Diarization)** (Streaming Sortformer v3, [OpenMDW-1.1](https://openmdw.ai/license/1-1/)) — диаризация спикеров, до 8 голосов; ONNX-экспорт из [altunenes/parakeet-rs](https://huggingface.co/altunenes/parakeet-rs).
- **[Google Gemma](https://huggingface.co/google/gemma-4-12b-it-qat-q4_0-gguf)** — Gemma-4 12B (перевод и vision), кванты от [unsloth](https://huggingface.co/unsloth/gemma-4-12b-it-GGUF) и [llama.cpp](https://github.com/ggml-org/llama.cpp), на котором они запускаются.
- **[chenmozhijin / BSRoformer.cpp](https://github.com/chenmozhijin/BSRoformer.cpp)** и **[GaboxR67](https://huggingface.co/GaboxR67)** — нативный движок сепарации с GGUF-моделями и чекпойнт Mel-Band Roformer.
- **[InsightFace](https://github.com/deepinsight/insightface)** (через [immich-app/buffalo_l](https://huggingface.co/immich-app/buffalo_l)), **[ByteDance LVFace](https://huggingface.co/bytedance-research/LVFace)**, **[deepghs](https://huggingface.co/deepghs)** (CCIP, детектор аниме-лиц), **[FaceFusion](https://huggingface.co/facefusion/models-3.1.0)** и **[WeSpeaker](https://huggingface.co/Wespeaker/wespeaker-voxceleb-resnet34-LM)** — модели лиц и голоса для кастинга персонажей.
- **[PaddleOCR](https://github.com/PaddlePaddle/PaddleOCR)** — PP-OCR, модели детекции и распознавания вшитого текста.
- **[ONNX Runtime](https://github.com/microsoft/onnxruntime)**, **[FFmpeg](https://ffmpeg.org)** со сборками [BtbN](https://github.com/BtbN/FFmpeg-Builds), **[JASSUB](https://github.com/ThaUnknown/jassub)**, **[Tauri](https://tauri.app)** и **[ort](https://github.com/pykeio/ort)**.
- **NVIDIA CUDA runtime, cuBLAS, cuFFT и cuDNN** — библиотеки, на которых работают GPU-пути.
- **Серёга (SilentBob)** — релиз 3.1.0: multi-take, эмоциональный референс, тайминг и редактор субтитров. **[@nevoin](https://github.com/nevoin)** — подробный лог в [#1](https://github.com/timoncool/dub-studio/issues/1), по которому найден баг ffmpeg 8. **[LongNT2011](https://github.com/LongNT2011)** — [PR #1](https://github.com/LongNT2011/dub-studio/pull/1) в его форке: исправление захардкоженного русского текста в английском интерфейсе, которое вдохновило работу над i18n.

## Поддержать автора

Я создаю опенсорс-софт и занимаюсь ИИ-исследованиями — большая часть в открытом доступе. Пожертвования позволяют делать и исследовать больше.

<!-- donate:start -->
<p>
<a href="https://app.lava.top/products/b2b5622d-76aa-4f3f-a551-863974877dc5/46fa7e6f-7a34-4c7c-b171-fab47d03eae0?currency=USD"><img src=".github/donate/ru-lava-button-0bfddc4f.svg" alt="Из любой страны, в том числе из Китая. Разовый донат · Ежемесячная поддержка. Visa · Mastercard · Apple Pay · PayPal · JCB · Diners Club · Discover · PIX · SEPA · iDEAL / Wero · Bancontact · MB WAY · «Мир» · СБП" width="450"></a>&nbsp;&nbsp;<a href="https://boosty.to/neuro_art"><img src=".github/donate/ru-boosty-button-48d10290.svg" alt="Из России, Беларуси и СНГ. Ежемесячная подписка. Visa / Mastercard из любой страны (USD, EUR) · карты РФ («Мир») · СБП · SberPay" width="370"></a>
</p>
<p>
<a href="DONATE.ru.md"><b>Все способы поддержки с инструкциями</b></a> · <a href="https://timoncool.github.io/dub-studio/donate.html">на сайте</a>
</p>
<!-- donate:end -->

## Лицензия

Код приложения — [MIT](LICENSE). **Модели — нет**: у каждой своя лицензия, а ниже то, что сейчас указано на страницах моделей. Прочитай их, прежде чем публиковать или продавать дублированное видео.

| Компонент | Лицензия | Что это значит |
|---|---|---|
| Higgs Audio v3 (Boson AI) | [Boson Higgs TTS 3 Research and Non-Commercial License](https://huggingface.co/bosonai/higgs-tts-3-4b/blob/main/LICENSE) | Бесплатно для исследований, личного использования и, по Creator Use Grant, для авторов, которые публикуют и монетизируют собственный контент, указывая Boson AI's Higgs Audio. Размещение модели для других, её распространение или встраивание в продукт или сервис для третьих лиц, включая сервис дубляжа, требует коммерческой лицензии Boson |
| Parakeet-TDT 0.6B v3 (NVIDIA) и его ONNX-экспорт | CC-BY-4.0 | Указывать NVIDIA |
| Parakeet Ultra (Moondream, на основе NVIDIA Parakeet-TDT) | CC-BY-4.0 | Указывать Moondream и NVIDIA |
| Nemotron 3 Diarization (NVIDIA) | [OpenMDW-1.1](https://openmdw.ai/license/1-1/) | Указывать NVIDIA; ONNX-экспорт из altunenes/parakeet-rs |
| CrisperWhisper 2.0 turbo (nyra health) | nyra health non-commercial research license | **Только некоммерческие исследования** |
| VoxLingua107 language id (SpeechBrain) | Apache-2.0 |  |
| Supertonic 3 (Supertone) | BigScience OpenRAIL-M | Прочитайте ограничения использования |
| Audio8 TTS Realistic-Air (Edge0) | Apache-2.0 |  |
| Qwen3-TTS (Qwen) и его дообучение на русские ударения | Apache-2.0 |  |
| Fish Audio Drama 3 | Fish Audio Research License | **Только некоммерческие исследования** |
| WeSpeaker ResNet34 | CC-BY-4.0 | Указать WeSpeaker |
| DPDFNet (Ceva) | Apache-2.0 |  |
| Silero VAD v6.2 | MIT |  |
| RUAccent | MIT |  |
| Gemma-4 12B (Google) | Apache-2.0 на странице модели, которая ссылается на [условия Gemma 4 от Google](https://ai.google.dev/gemma/docs/gemma_4_license) | Прочитай оба |
| Mel-Band Roformer voc_fv6 (GaboxR67), GGUF от chenmozhijin | На страницах моделей лицензия не указана; движок BSRoformer.cpp — MIT | Перед коммерческим использованием спроси авторов |
| Детектор лиц SCRFD (InsightFace buffalo_l) | InsightFace: предобученные модели **только для некоммерческих исследований** | Кастинг реальных лиц подпадает под это ограничение |
| LVFace (ByteDance) | MIT |  |
| CCIP (deepghs) | OpenRAIL | Прочитай ограничения на использование |
| anime_face_detection (deepghs) | MIT |  |
| Окклюдер xseg_1 (модели FaceFusion) | На странице модели лицензия не указана | Перед коммерческим использованием спроси авторов |
| WeSpeaker ResNet34-LM | CC-BY-4.0 | Указывать WeSpeaker |
| PP-OCR (PaddleOCR) | Apache-2.0 |  |
| llama.cpp, ONNX Runtime, BSRoformer.cpp, JASSUB | MIT |  |
| FFmpeg (сборка BtbN) | GPL-сборка FFmpeg | Идёт отдельной программой и не линкуется в приложение |
| NVIDIA CUDA runtime, cuBLAS, cuFFT, cuDNN | Собственные условия NVIDIA | Скачиваются у NVIDIA и с PyPI, в репозитории не лежат |
