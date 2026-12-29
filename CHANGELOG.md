# Changelog

What changed, newest first. Dates are release dates; the app is versioned by its Windows
build. Every change a user can see is written here in the commit that makes it, and the
release notes on GitHub are taken from the release's section.

## 2026-11-11 — 4.6.0

### Added

- **«Speakers and voices»** ([#59](https://github.com/timoncool/dub-studio/issues/59)): one list in the voice panel, in both voice modes, gives every speaker a row with the gender measured from their voice, the voice (clone from video, or a library voice with a listen button), and «From speaker» that makes their voice of their longest line and gives it to them; «Match by gender» deals the library's voices to the speakers by gender, the speaker who talks most first.
- **Your own voices in the library** ([#59](https://github.com/timoncool/dub-studio/issues/59)): «Import» adds your own voice files (WAV, MP3, FLAC, M4A, OGG), brought to the reference loudness, or a .zip of voices exported by Speech Studio with their texts and cards; a voice already there is skipped, a different one under a taken name gets a number. MCP: `voice_import`, `voices_import_zip`, `project_speakers`.
- **Audio8 TTS as a voicing engine**, as in Speech Studio: Audio8 Realistic-Air (Q8_0, 1.5 GB, 23 languages with Russian) runs in the audio.cpp server on the build of the voicing device, clones each speaker from their reference and its text, takes the project's language as its hint and leaves out the codec's closing frame, which sounded as a click. Chosen in Settings → Models → Voicing beside Higgs, Drama 3, Qwen3-TTS and Supertonic 3; Higgs stays the default.
- **The voice catalogue as in Speech Studio**: «More voices» lists the 1,600 voices of the updated dataset with their name, gender, age (adult or child), language, description, length and year of birth, searches every one of these, filters by gender, age, language and length, plays a voice before you take it, and downloads the picked voices or everything the filters show; the MCP tool `voices_catalog` takes the same filters. A voice taken from it is named in the studio as the catalogue names it («Алана Хасанова»), voices taken before get their names the next time the catalogue opens, and a voice you rename keeps the name you gave.
- **The interface can be scaled**, as in Speech Studio: Settings → Interface → Interface scale draws the whole studio from 90 to 150 % and keeps it for the next start; Ctrl + plus and Ctrl + minus change it, Ctrl + 0 returns to 100 % (Ctrl with the mouse wheel stays the timeline's zoom and the preview's seek). Clicks and drags on the timeline land where they point at any scale.
- **A graphics card to run on, when a computer has more than one NVIDIA card**, as in Speech Studio (Settings → Models → Graphics card; from the next start): the studio and every engine it starts see that card alone. The card the studio names, its memory and the resource monitor are the card CUDA really uses, found by its PCI bus id, not the first card the driver lists; a chosen card that is no longer in the computer is said in Settings, instead of the work landing on another card.
- **Silence compaction before analysis**: `compact_silence` of `/projects/{pid}/analyze`, MCP `project_analyze` and `transcribe_file` (off by default) squeezes every pause quieter than −60 dBFS and longer than 20 s down to 20 s, so separation, diarization and recognition of a 5-hour Discord track with 70 minutes of speech run over less than three hours and about twice as fast. Lines, word timings and the clean voice stay on the video's own time; pauses over a minute are kept in the project, and the text transcript of `transcribe_file` marks them with a «— пауза N мин —» line. When it would cut less than a minute, or with imported subtitles, the analysis runs on the original recording and says why. From [pull request #61](https://github.com/timoncool/dub-studio/pull/61) by lostintired.

### Fixed

- **Temporary server files.** Starting a voice server no longer overwrites logs from an earlier session. Dub Studio removes its own temporary files when the server stops.
- **Slow translation servers.** If a server accepts your request but takes too long to answer, Dub Studio now reports a timeout instead of saying the server is unreachable.
- **Russian numbers are voiced as words**, with the same rules as Speech Studio: before a Russian line goes to the voice, numbers, dates, years, centuries, times, ordinals, fractions, money, units, phone numbers, mail and site addresses become words in the case and gender their sentence asks for («в 1945 году» → «в тысяча девятьсот сорок пятом году», «150 руб.» → «сто пятьдесят рублей»); the engines' tags stay as they are.
- **A voice download that broke off goes on from where it stopped**, as in Speech Studio: a catalogue voice or the voice pack takes the rest of the file up to three times, and the part stays for the next press.
- **A recorded voice no longer voices every speaker**: with several speakers the recording goes to the library and the journal says to give it to a speaker in «Speakers and voices»; with one speaker it becomes their voice as before.
- **A take's card names what Higgs and Audio8 were given** (their own sampling, seed and cap) instead of the steps of the retry ladder.
- **Reference candidates are checked in the language of their text**: the source language the project was given, else Russian for a Cyrillic transcript, so a speaker with an accent is not heard as Ukrainian and refused; references prepared for Higgs leave the studio's cache after 30 days unused.
- **Translation starts on graphics cards of 8 GB and less**: the translation server (llama.cpp) is no longer told to put every layer on the card; it fits the layers and the context to the memory the card has free, so Gemma loads where it stopped with 0xc0000409.
- **A cloud translation answered «409 Conflict» is tried again**: a provider's concurrency conflict (Gemini's ABORTED) is passing, as the OpenAI libraries treat it, and no longer stops the analysis on the first answer.
- **A cloud translation that is rate-limited waits as long as it is asked** (up to a minute) before the next try, and a server that cannot be reached is named by its host, with a hint to check the proxy.
- **Voicing does not start into a known failure**: with OpenRouter or Google chosen for voicing and no key, or OpenRouter without a voicing model, the window says what to add in Settings instead of a job that fails on every line.
- **The playhead moves smoothly while the dub plays** ([#53](https://github.com/timoncool/dub-studio/issues/53)) and the timeline follows it.
- **Engines and tools up to date**: the audio.cpp server (Higgs, Audio8, Supertonic, CrisperWhisper, Parakeet, Nemotron) on its authors' latest engine, with voicing sent with less delay and no copies off the graphics card only for the log; the translation server llama.cpp b12248 (b11900 before; CUDA 13.5 on Windows and Linux, the same Ubuntu 22.04 limit for its CUDA build), ONNX Runtime 1.31.1 (1.28.2 before) with its Rust binding ort 2.0.0-rc.15, which fixes over 30 cases of undefined behaviour and memory leaks, yt-dlp 2026.10.26 and ffmpeg of 31 October. The update removes the former ONNX Runtime.
- **Downloads through a proxy whose password has special characters** (`/ ? # :`, a space, non-Latin letters) now work instead of being refused, as in Speech Studio; the libraries the studio is built on are updated.
- **ONNX Runtime that does not load is named instead of breaking the job**: when its library cannot load (a missing Visual C++ runtime, error 1114), the job that needed it stops with an error naming the file, where before it failed inside the library.
- **An updated engine leaves no files of its earlier version behind**: a download unpacked over the version before it removes that version's files the new one no longer has.
- **Supertonic 3 voices every speaker** ([#54](https://github.com/timoncool/dub-studio/issues/54)): a speaker whose gender did not come out of the recording (or a project without separated vocals) gets a Supertonic voice in turn, and a speaker given a recorded voice or left cloning in the pack list gets one by gender; such a speaker no longer went to clone the project's reference, which Supertonic cannot, failing every line until the render stopped.
- **«Voice from speaker» gives the voice to that speaker only** ([#58](https://github.com/timoncool/dub-studio/issues/58)): the voice made from SPK N goes to SPK N's place in the per-speaker list, and the others keep their voices or go on cloning their own, where before every speaker was voiced with the last voice made. The per-speaker list offers «Clone from video» for a speaker.
- **The Mac app opens its interface**: it finds what it ships inside the app (Contents/Resources) and keeps its models and projects in ~/Library/Application Support/Dub Studio, as Speech Studio does, where before the window showed only «the frontend is not built». A Mac is no longer told that it lacks an NVIDIA driver: its engines run on Metal, and the driver is not among the components it needs.
- **The Linux .deb installs the sound library it needs**: it depends on libasound2 (libasound2t64 on newer Ubuntu), as Speech Studio's does, so the studio starts on a clean system instead of failing on libasound.so.2.
- **Higgs no longer stops a render with «too many failed voicing attempts»** ([#60](https://github.com/timoncool/dub-studio/issues/60), [#56](https://github.com/timoncool/dub-studio/issues/56), [#54](https://github.com/timoncool/dub-studio/issues/54)): it voices with the sampling audio.cpp gives the model (at the low temperatures Dub used, Higgs often spoke past the end of a phrase and ran into its token cap); a phrase that still runs long comes back with its sound and is judged by its length, as in Speech Studio, and a defective take is a defect of that phrase only — the least damaged take with speech is kept, or the original line. Only an engine that keeps failing stops the render.
- **Higgs takes any clone reference**: a reference is brought to the form the model's codec takes (mono 24 kHz, a whole number of codec steps, a second at least) in the studio's cache, so a short or odd-length reference is no longer refused, and a speaker recorded far below speech level is raised to it (Higgs speaks at the level of its reference, and such a speaker's every take was refused as silence); a server that ended before a phrase began is started again and asked once more; a phrase waits for the engine as long as it takes on this computer instead of a fixed 45 s, so a slow card is not stopped as hung.
- **CrisperWhisper recognises recordings of many hours**: it hears a long recording in pieces of up to 90 seconds cut at its pauses (Silero VAD), as Parakeet Ultra does, instead of the whole file at once, which failed with «invalid decoder prompt or token limit» once the model lost its thread on silence, music or noise. A piece ends where the diarization hears another speaker if it can, and the lines are made from the words of all pieces at once, so a phrase is not split where a piece ends. A piece on which the model still loses its thread is recognised again in parts of 30 seconds, and the progress says so. Under «Auto» the language is heard once, at the start of the recording. A project analysed before recognises its speech anew. From [pull request #55](https://github.com/timoncool/dub-studio/pull/55) by lostintired.

## 2026-10-28 — 4.5.1

### Fixed

- **Every engine runs on any x86-64 processor, with or without AVX2**: the audio.cpp server (Higgs, Supertonic, CrisperWhisper, Parakeet, diarization), recognition (transcribe.cpp), Qwen3-TTS and the voice separator (BSRoformer) now come with a processor build for every instruction level and load the one this processor runs best, instead of the AVX2 build alone; 4.5.0 refused these engines on a processor without AVX2. The new builds are downloaded once after the update.

## 2026-10-27 — 4.5.0

### Changed

- **Qwen3-TTS on CUDA 12.9, Vulkan, the processor, Linux and the Mac**, as in Speech Studio: the engine (qwentts.cpp engine-0.2.0, engine-0.2.1 on the Mac) is one library, and the voicing device of Settings → Models adds the module it runs on — CUDA 13 or 12.9 for the card, Vulkan for a card of another make — while the processor needs none and the Mac runs it on Metal. A render fetches the module of the device chosen; an installed studio counts the former engine as missing and downloads the new one in its place.
- **Vulkan for every local stage**, as in Speech Studio: voicing (Higgs and Supertonic), recognition (the audio.cpp server and transcribe.cpp), separation and diarization each offer Auto, GPU (CUDA), Vulkan and CPU in Settings → Models; «Auto» takes Vulkan on an AMD or Intel card, and the GPU tab opens on any card that runs CUDA 13 or 12.9. transcribe.cpp has its Vulkan build as a component of its own.
- **Google Gemini voicing plans a render as Speech Studio does**: a new «Auto» mode sends up to 10 phrases as direct requests and more as one Batch at half the price; direct requests are retried on rate limits and server errors, a refusal for money or access stops the rest at once, and the reasons Google gives are told in plain words. Every phrase voiced is kept in the project and is not paid again; a phrase Google refused names why. Settings → Models (Google) shows what the cloud cost so far and takes a daily limit for agents and programs.
- **Noise out of a library voice**, as in Speech Studio: DPDFNet (10.5 MB) cleans a voice's reference before cloning, with a limit of how far the noise goes down; the original is kept in voices/.originals and comes back with one call. Renaming or deleting a voice takes its original along.
- **Parakeet Ultra hears a long recording in pieces cut at its pauses**, as in Speech Studio: Silero VAD v6.2 (1.2 MB, run by transcribe.cpp) finds where the speech is, so silence does not go to the recognizer and a piece never ends mid-word.
- **Gemma runs on the llama.cpp build of the card**, as in Speech Studio: CUDA 13, CUDA 12 on older cards and drivers, Vulkan on a card of another make, the processor without one. On a Linux whose glibc is older than 2.38, which the CUDA builds of llama.cpp need, it takes the Vulkan build, and Settings → Models says why.
- **The voicing model stays loaded between renders**, as in Speech Studio: voicing a phrase again or the next render takes the model already on the card instead of loading it anew. It leaves after the minutes of Settings → Models → «Unload the voicing model after idle» (15 by default, or never), before the studio's own Gemma starts, on a card under 12 GB before recognition and separation, and when its engine stalls.
- **One Windows installer**: the release has the NSIS setup.exe and the portable build; the MSI is no longer made, as in the other studios. A studio installed from an MSI of an earlier version is updated by running the new setup.exe.
- **Supertonic 3 voices in the audio.cpp server**, as in Speech Studio: the server reads the installed int8 model as it is, on the build of the voicing device (the card's CUDA build, Vulkan or the processor); ONNX Runtime no longer runs it. Voicing a dub's audio alone fetches the server build it needs, as a render does.
- **Diarization runs in the audio.cpp server**, as in Speech Studio: Nemotron 3 Diarization reads the installed model as it is, on the build of the diarization device — the card's CUDA build (13 or 12.9), Vulkan or the processor — and leaves the card when the speakers are found; a job fetches that build, and diarization no longer needs ONNX Runtime for the card and cuDNN.
- **Parakeet TDT v3 and Nemotron 3.5 recognise in the audio.cpp server**, as in Speech Studio: the server reads the same GGUF, on the build of the recognition device — the card's CUDA build, Vulkan on a card of another make, or the processor — and Higgs voices take the build of the voicing device the same way; Parakeet Ultra stays on transcribe.cpp. The server's other builds are components of their own, fetched when a stage is set to them.
- **Recognition of other languages is CrisperWhisper 2.0 turbo** instead of Faster-Whisper: 99 languages with word timestamps, run by the audio.cpp engine on the graphics card or the processor. When the source language is left on Auto, the VoxLingua107 language id hears it first; a language CrisperWhisper does not know is named in the error instead of being read as English. Settings → Models offers one model, without a choice of size and compute; the old Faster-Whisper program, its CUDA 11 libraries and its models are removed by the update screen once their replacement is in place (a model another program shares stays with it). Its licence is nyra health Non-Commercial (LICENSE.md beside the weights).
- **Fresher tools**: the transcribe.cpp engine 0.1.4 (transcribe 0.4.1) for recognition, llama.cpp b11900 for translation, FFmpeg of 30 September, yt-dlp 2026.10.21 with deno 2.9.8 for links; an installed studio counts the older ones as missing and downloads the new ones in their place.
- **Higgs Audio v3 voices run in the audio.cpp engine** (a server process of the studio) instead of the old library: a stop ends the phrase being spoken at once, and the weights leave the card when voicing is done.

### Added

- **The update screen**: the first start after an update that changes the studio's engines and models shows what is updated (old → new, size), what is new and what is no longer needed (the space it frees), each with the reason. One button downloads it all and then removes the old files; nothing is removed before its replacement is in place, so a cut-off update leaves a working studio. «Later» puts it off; Settings → Models keeps it under «What changed in this release», and agents have it as `models_update_plan` and `models_update_apply`.
- **News and notices of the studios' service in full**: a notice can now open as a window over the studio, which waits until nothing is being made (analysis, voicing, export); notices show in the sections they are meant for, carry their picture, buttons and the ad label where there is one, and a button can lead to the news, the settings, the models or «About».
- **The project's glossary helps CrisperWhisper spell its terms**: the source terms of the glossary go to recognition as words to expect, so names and terms come out as the glossary writes them.
- **The emotion of the original, per project** ([#44](https://github.com/timoncool/dub-studio/issues/44)): with the cloned voice, the editor's voice section chooses it for this project: in every line (each line is cloned from its own piece of the original, so shouting and whispering carry over, but the timbre can shift from line to line), one voice per speaker (every line from the speaker's one reference, a steady voice for a narrator or a lecture), or as Settings - Quality says. Agents set it with `voice_emotion_set`.

### Fixed

- **macOS takes its own engines**: on a Mac the studio downloaded the Linux builds of its engines and tools; it now takes the Mac's (the Metal build of the audio.cpp server, transcribe.cpp, BSRoformer and llama.cpp for Apple silicon, ONNX Runtime for macOS, ffmpeg and yt-dlp for macOS), opens files with `open`, and restoring a deleted project says to put it back from the Bin in Finder, which macOS leaves to it.
- **Voice separation on Linux and on older NVIDIA cards**: the studio takes the studios' own builds of BSRoformer.cpp (CUDA 13, and CUDA 12.9 for cards and drivers CUDA 13 does not run) instead of the author's, which on Linux needed a newer system than Ubuntu 22.04 and its CUDA libraries from the build machine, and on Windows compiled itself for the card on the first run; separation on the card now opens on any card a CUDA build takes.
- **Speech recognition on older NVIDIA cards and drivers runs on the card**: where CUDA 13 does not run (a driver before 580, a card before Turing), recognition took the processor; it now takes the transcribe.cpp engine built for CUDA 12.9 (and CrisperWhisper the CUDA 12.9 audio.cpp server) with the CUDA 12.9 runtime, and «GPU» is open for recognition there.
- **An engine taken from another program counts as installed**: the install record of the older build it replaced stayed beside it, so the studio kept it uninstalled and asked for it again; that record now goes with the old file and the new one is recorded as what it is.
- **A program's own file is no longer lost when another program's copy cannot be taken**: at start the studio takes what another program already has, and a file on another drive (where it cannot be linked) left the studio's own older file deleted, so yt-dlp or an engine went missing until it was downloaded again; now the own file is replaced only by a finished link or copy.
- **Linux: Higgs voices and CrisperWhisper run again**: the studio installs the audio.cpp server on Linux too (CUDA 13, or CUDA 12.9 with its runtime for older cards) instead of the engine library it no longer runs, and makes the programs it unpacks executable; Windows takes the same server release.
- **The log on disk survives a crash**: `logs/dub-studio.log` gets every line as it is written, with panics and, on Windows, a crash of an engine library (its exception code and module); it goes into the bug report package, and past 8 MB the older part is kept as `dub-studio.old.log`.
- **An engine or program counts as installed only as the pinned build**: a file of the right size but another build (an older engine, one another program left) is hashed once, and the studio downloads the pinned one in its place.
- **Downloads trust the system's certificates**: behind a proxy or an antivirus that checks HTTPS with its own certificate installed in the system, models and engines download instead of failing on the certificate; the check of a large download now moves the bar instead of standing at 100 %.
- **Linux and macOS know the free space of the models folder**: First run said the free space is unknown, and a download too big for the disk was not stopped before it began.
- **Linux: the system's ffmpeg and other programs of the computer start from the AppImage**: they no longer load the image's own libraries (on systems newer than Ubuntu 22.04 ffmpeg stopped with «undefined symbol vaMapBuffer2»); yt-dlp, the file manager and the browser start the same way.
- **Settings → Models keep their place**: the list no longer jumps back up after a choice, and its buttons are no longer rebuilt every few seconds.
- **The status line names the translator the studio really uses**: Gemma's file, the OpenRouter or local server model, or the agent (MCP); it showed Gemma whatever was chosen, and it now follows a preset or a change in Settings at once instead of after a restart.
- **A hardware preset moves every stage and stays shown**: «CPU + cloud» left recognition, separation and diarization on the card when they had a device of their own, and Settings → Models showed the recommended preset again once reopened; now a preset sets the device of each stage, and the list shows the preset the settings are on, or Custom.
- **A Higgs line longer than its slot is no longer cut as a runaway**: the token cap of a line is the larger of its slot's and its own text's (the cap the studios share, by the line's length and script, so Chinese, Japanese and Korean get the time their syllables take), and a line that runs to the cap is retried as a runaway take instead of stopping the voicing as an engine error.
- **Speech recognition no longer closes the studio on processors without AVX-512** ([#46](https://github.com/timoncool/dub-studio/issues/46)): the transcribe.cpp engine of 4.4.0 was built for the processor it was built on and used AVX-512 instructions, so on most Intel and older AMD processors the first recognition stopped the program without a word, on the card and on the processor alike. The engine is now built for every x86-64 processor with AVX2 (Intel since 2013, AMD since 2017), as fast as before, and on a processor without AVX2 the studio says so instead of closing.
- **Whisper no longer writes over the silence at the end of a file** ([#45](https://github.com/timoncool/dub-studio/issues/45)): words lying wholly in a silence of the recording (at least 0.3 s, 30 dB under its speech) are dropped, and a word's end stops where the speech does, so "subscribe to the channel" over a file's quiet tail is gone and the last line ends with its voice; the check of the voiced lines by ear reads them the same way.
- **Separation works in folders with non-Latin names**: the BSRoformer engine reads its paths through the old narrow command line, so a model or project under a Cyrillic folder failed with "gguf_init_from_file: failed to open GGUF file"; it now gets the short 8.3 names of such paths, and on a disk without short names the error says to move the folder. The engine's own error line comes first in the message.
- **Diarization on the processor downloads ONNX Runtime before the job** when it is missing, instead of stopping the analysis with "Failed to load ONNX Runtime dylib".
- **Stopping a job or a link download no longer hangs** when Windows' process service (WMI) is stuck: the studio ends its processes itself instead of through taskkill.
- **A damaged or not fully downloaded file is refused when it is opened**, with its name and what is wrong with it, instead of becoming a project on which every analysis and render stopped with "ffprobe exited with code 1 … Invalid data found when processing input". So is such a file downloaded by a link.
- **Separation of recordings longer than about 6 h 45 min**: their 44.1 kHz audio is larger than a plain WAV can hold (4 GB) and is now written as RF64, and a WAV whose size is left unknown is read to its end, instead of stopping with "Ill-formed WAVE file: data chunk length is not a multiple of sample size". The separated vocals and music of a recording longer than about 3 h 20 min are written the same way; before, their size wrapped past 4 GB and the stems came out cut short.

## 2026-10-21 — 4.4.0

### Changed

- **First run asks only what to have**: voices, recognition (one Whisper model or none) and extras; the engines, runtimes and the build for this computer's card come with them by themselves, named in one line with their size.
- **Speech recognition on transcribe.cpp.** Parakeet-TDT v3 and Parakeet Ultra run as GGUF Q8_0 on the transcribe.cpp engine instead of ONNX Runtime, and the model loads once for a whole job and leaves the card when the job ends; the full-precision fp32 variants are gone, a choice of them now takes the Q8_0 of the same model. Whisper stays on faster-whisper for its word times. The engine and the models are the ones Speech Studio uses, so either program takes them from the other. Checking the voiced lines by ear recognises them in batches.
- **Recognition without an NVIDIA card.** transcribe.cpp comes in a CUDA build and a processor build; the one for where recognition runs (Settings - Models, Recognition: GPU or CPU, or Auto by the card) is the one downloaded and used, and switching takes effect on the next job without a restart.
- The ONNX Parakeet models of 4.3 and earlier (int8, fp32, Ultra, Ultra int8; up to 5.7 GB) are removed at start: transcribe.cpp does not read them.

### Fixed

- **Whisper is downloaded on first use, as Parakeet is.** A job whose recogniser is Whisper fetches its program and the model the settings name (and its CUDA libraries when recognition runs on the card), then runs on it; before, a Whisper chosen but not downloaded silently ran Parakeet.
- **Whisper on the graphics card keeps int8 weights** (int8_float16 by default); only the int8 computes are offered, and a saved float16 or float32 falls back to the default.
- **A Whisper that fails on the graphics card says so** and tells to choose the processor for recognition, instead of running again on the processor without a word.
- **The recognition model leaves the graphics card when a job ends**, so its memory goes back to voicing and translation.
- **The status line names the recogniser that runs**: the transcribe.cpp model, its quantization and build, or Whisper's model and compute (it showed the ONNX Parakeet int8 of before).
- **The voice pack is taken from another program** (Speech Studio) whose voices folder has all of its files, each checked by its SHA-256, instead of downloading it again.
- **A recognition model chosen but not downloaded is downloaded before the job**, in analysis and in subtitle alignment, instead of failing with "TDT model path must be a directory"; so is the engine build of the chosen backend.
- **The hardware preset names a card's memory as its box does**: an RTX 4090 is 24 GB, not 26 (memory is counted in 2³⁰-byte gigabytes, as the resource monitor already did); so is the diagnostics report.
- **The first-run screen's component ticks and Download buttons carry the component's name**, so an agent and a screen reader know which one they are; so do the Download and Re-download buttons in Settings - Models.

## 4.3.1 — not released on its own; its fixes are part of 4.4.0

### Fixed

- **Cloud speech recognition takes long videos.** OpenRouter's providers refuse a body over 25 MB and stop a request after a minute, so a recording longer than about ten minutes failed with 413; it now goes in pieces of up to five minutes, cut in a quiet moment, and the times are joined back.
- **A line the voice returns empty no longer stops the dub.** Drama 3 and Qwen3-TTS could give a line no sound at all; the empty take was kept, its length could not be read and voicing stopped on it again at every Continue ("seg_sNNN.wav: could not determine the duration"). An empty take now counts as silence and is generated again, and after the last attempt the line keeps its original voice ([#36](https://github.com/timoncool/dub-studio/issues/36)).
- **The studio's own ffmpeg comes first.** A downloaded ffmpeg is now called by its full path, so an older ffmpeg on the system no longer takes its place (Windows finds a program by name in its own and system folders before PATH), and a system ffmpeg too old for the studio (its `amix` has no `normalize`, before 4.4) no longer counts as installed ([#34](https://github.com/timoncool/dub-studio/issues/34)).

## 2026-10-16 — 4.3.0

### Added

- **Drama 3 voice** for NVIDIA cards from 6 GB: a local expressive voice that clones each speaker, chosen in Settings like the other voices. On a card under 24 GB its experts (18 GB) live in RAM, so it needs 32 GB of RAM there; Settings set how much video memory it takes (Auto, or 5 to 24 GB by hand). The sound is the same, less video memory is slower: on an RTX 4090 about 8x real time with the whole model, 4.7x at 12 GB, 3x at 8 GB, 2.2x at 6 GB.
- **Qwen3-TTS voice** (1.7B, Q4_K_M or Q8_0, about 3 GB of video memory): clones each speaker from their own lines, or gives a character one of the model's nine ready voices, picked in the cast list and heard before the dub. Its engine (qwentts.cpp, every NVIDIA card from the RTX 20 series, Windows) is downloaded with it, and its files are taken from Speech Studio when it is installed on the same computer.
- **Russian stress for Qwen3-TTS**: a small add-on for a Russian dub cloned with Qwen3-TTS. A plus before a vowel in a line (з+амок, зам+ок) puts the stress exactly there; the marks stay out of the subtitles and are dropped for the other voices.
- **Supertonic 3 voice** (int8, about 0.6 GB): a fast fourth voice engine with ten ready voices in 31 languages. It does not clone: each speaker gets a voice by gender, or the one picked in the cast list.
- **Russian stress by RUAccent**: Russian lines voiced by Qwen3-TTS with the stress add-on or by Supertonic 3 get their stress and the letter ё placed automatically, homographs read by their meaning (зам+ок / з+амок); a plus you put yourself is kept. An optional larger homograph model in int8 gets more of them right.
- **The translator knows who speaks.** Each line goes to the translation model with its speaker's gender, measured from the pitch of several of their longest lines, so a woman says «я сказала» and a man «я сказал»; for Russian a line in the other gender's first-person form is asked again. A source word left in Latin in a Russian (or other non-Latin) translation is asked again too; names and brands stay.
- **More checks of a take's sound.** A take where a piece of the line sounds twice, that ends with a click or an extra word, or that is mostly silence is regenerated; for cloud voicing these and a whistle or hiss in its pauses are named in the log (cloud voicing is paid and is not repeated on its own). A dub voice of the other gender than its speaker gets a warning in the log.
- **Check by recognition compares letters too.** A take is redone only when neither its words nor its letters match the text («на хер» and «нахер» are no longer a mismatch), and also when a word said once in the text is heard twice.
- **Looped recognition is dropped.** A recognised line that repeats one word over and over, comes right after itself or three times in a video, or holds a word over 25 letters is hidden when no voice is heard on it and marked when one is.
- **Text for the voice.** Words in capitals are voiced as words, abbreviations stay; leftover markup signs (`_ | ~ ^ \ { } < > # *`) are not voiced. The shown text does not change.
- **Settings › Quality by stage**: recognition, translation, voicing, take checks and diagnostics; every check above is its own switch, and a sub-check works only while its check is on.
- **Your agent as the language model.** Settings › Models has a fourth provider beside Gemma, a local server and OpenRouter: Agent (MCP). Translation, shortening, the glossary and the look at the frames go to the agent connected over MCP (Claude Code, Codex and others on their own subscription), which takes each request with `assistant_requests_wait` and answers with `assistant_request_answer`; frames come to it as files on this computer. Settings show whether an agent is connected and how many requests wait.
- **Ask before the cloud.** The first time a stage would send the video's sound, text or frames to OpenRouter or Gemini, the studio asks, saying what goes where; the answer is kept for that stage. Settings › Anonymous statistics shows where each stage runs now and lets a stage be asked again; a stage kept on this computer stops the task with a line in the journal.
- **Deleted projects go to the recycle bin and come back.** Deleting no longer asks first: a note with Restore stays for ten seconds, and a project can also be restored from the system's recycle bin; agents have `project_restore`.
- **Activity journal across restarts.** The journal in the status bar is kept by the studio, with what an agent changed over MCP worded in the window's language; agents read and add to it with `journal_*`, and the bug report takes it along.
- **Diagnostics in Settings › Quality**: the graphics card, driver and CUDA, ffmpeg, which components are in place and which libraries are missing, the log folder, and a report pack to attach to an issue (no keys inside); agents have `diagnostics_*`.
- **Theme**: dark, light or as the system is, in Settings › Language & sounds; lists open in the theme's colours.
- **Model downloads ask first** with the download size, the space needed on disk and free, and the video memory the model takes; a model that does not fit the card offers no download.

### Fixed

- **Speaker gender from several lines.** The gender shown in the cast list and used to pick cloud and Supertonic voices is measured on up to five of the speaker's longest lines and taken only when two thirds of them agree, instead of on the single longest one.
- **No clipped peaks in local voicing.** A take louder than full scale is turned down before it is written instead of having its peaks cut.
- **Closing the window while tasks run asks first.** What is done stays in the project, and Continue goes on from there.
- **Errors stay until closed.** An error in the files panel shows its whole text with Copy, Diagnostics and Report a problem instead of one cut line.
- **A dropped connection no longer fails a task.** When the window loses a task's progress stream, it asks the task how it ended instead of reporting it lost.
- **The studio speaks the window's language from the start.** The language is kept across restarts, so messages before a window opens are in it too.
- **Chinese, Japanese and Korean takes are checked character by character.** A line with no spaces is no longer one long word that a single misheard sign fails, and a repeated piece is caught in these languages too.
- **An agent reads the window as you see it**: a button's words come before its tooltip, a collapsed section says it is closed, and a click names the row it was in.

- **An agent's command to a closed window fails at once.** A window that closed without saying so kept the agent waiting for its answer until the timeout; the command now fails as the window goes, and the next call reaches another open window or says none is open.
- **Analysis downloads ffmpeg when it is missing** instead of stopping on every file with "ffprobe not found". A project opened by its link, or a start when the first-run check did not answer, reached the editor without the first-run screen, and nothing fetched the tools afterwards.

## 2026-10-11 — 4.2.2

### Fixed

- **The first-run screen accepts the variant you pick.** Choosing Parakeet Ultra (or another quant of a model) instead of the default no longer leaves the screen waiting for the default after the download ([#26](https://github.com/timoncool/dub-studio/issues/26)). The screen now says in so many words what is still needed to start, the header no longer says "Ready" before anything is downloaded, optional parts are marked optional instead of recommended, the button says what it downloads, and every part is described by what it does for you instead of by its technical name.
- **Translation downloads its Gemma when it is missing**, with progress in the same job, instead of failing after the whole video was transcribed.
- **ffprobe is checked with ffmpeg.** An ffmpeg found on the system without ffprobe beside it no longer counts as installed: the studio downloads its own pair, and analysis no longer stops with "ffprobe not found". A failing ffprobe now says why, and a container without a duration is measured from its streams.
- **Subtitles burn on any driver.** The bundled ffmpeg encodes on the graphics card only from NVIDIA driver 610; with an older driver, or with the studio running on the processor, the video is encoded on the processor and the render log says why.
- **Playback on Linux.** The AppImage now carries the GStreamer libraries and plugins the window plays video and sound with, so playback no longer depends on what the system has installed.
- **Character casting runs on the graphics card** when the studio does: face detection, face and voice recognition are three to nine times faster, with the same results.

## 2026-10-10 — 4.2.1

### Added

- **News strips.** Short notes from the author appear as a strip across the top of the window, in the window's language, with a link and a close button; the first one is about YuE2 Studio, the song studio. A closed strip does not come back.

### Fixed

- **Links in the window open in the default browser.** In the desktop app a link meant for a new tab did nothing (About, news, release notes, support, the driver page); it now opens in the system's browser.
- **The original file name instead of source.mp4.** The transcript's header, the Files panel, the several-languages view and the downloaded export (`<name>_dub.mp4`) carry the name of the file you opened.
- **The update question is in the window's language** instead of always in Russian.
- **The day's statistics leave when the app closes** instead of at its next start.

## 2026-10-10 — 4.2.0

### Added

- **Start in the silence** (Settings - Quality, off by default; [#16](https://github.com/timoncool/dub-studio/issues/16)): a voiced line longer than its slot starts earlier, up to a second, into the silence before it, and keeps its pace instead of being sped up; it still ends where the original does. Only silence counts: no earlier line of the original reaches into it and the dub is not running late. The editor's fit forecast takes the same shift, the render journal says how many lines started earlier, and agents set `lead_into_silence`.

### Fixed

- **Models a card cannot hold are not offered.** The first-run screen picks, for each model, the largest quant that fits the card's video memory (a 6 GB card gets Higgs Q6_K instead of Q8_0) and does not let you pick one that will not fit; Settings marks such variants and does not download them. When no variant of a model fits, that stage stops holding up the first run and the screen says to run it on a server or in the cloud.
- **The local voice on a card it cannot run on** stops with a message naming the card and what it needs (an NVIDIA card from Turing on, driver 580 or newer) and pointing to the Google and OpenRouter voices, instead of failing inside the engine.
- **Local voice on Linux from Turing on.** The Higgs engine for Linux was built for RTX 30 and newer only; it is now built from its source for Turing, Ampere, Ada, Hopper and Blackwell, as on Windows, and the setup screen offers the new engine once, in place of the old one.
- **The voice check after dubbing no longer holds two models in video memory.** With the check on, Higgs is unloaded before the recogniser listens and loaded again only to voice the lines that failed, so 6-8 GB cards no longer run out of memory there.

## 2026-10-10 — 4.1.1

### Fixed

- **Statistics name the models of each stage** (voice, recognition, translation, frame analysis, separation)
  with how many jobs used them, and a failed job reports its reason, with paths, names, links and quoted text
  cut out on this computer before it leaves.
- **Local voice on every NVIDIA card from Turing on.** The Higgs engine was built for RTX 30, 40 and 50
  only, and on a GTX 16 or RTX 20 card (and on A100 or H100) voicing stopped as the model loaded. The
  engine is now built from its source for Turing, Ampere, Ada, Hopper and Blackwell alike; the setup
  screen offers the new engine once, in place of the old one.
- On the first-run screen the statistics checkbox, its label and What is sent stand on one line in one
  colour; the link sat lower than the label and in another colour.

## 2026-10-09 — 4.1.0

### Added

- **Everything the studio says is in the window's language.** Progress, errors, setup and download messages, casting, the voice library and the reports an agent reads come from the server in the six languages of the window, not in Russian or English whatever the window shows (#7).
- **Even out loudness** is a switch beside the track gain, on by default as before: every phrase is brought to one level and the dub to -14 LUFS with a -1 dBTP ceiling, as streaming platforms play it; off, the mix stays as it came. Agents use `loudness_set`.
- **Anonymous statistics and news from the hub.** The first-run screen and Settings - Anonymous statistics have a checkbox, on by default, with which the app sends once a day how many tasks finished, failed or were cancelled, its version, the OS and the class of the graphics card - never videos, transcripts, translations, voices or file names; What is sent shows the report, and DO_NOT_TRACK=1 or STUDIO_TELEMETRY=0 turns it off entirely. News from the author arrive without an update, on top of What's new.
- **Parakeet Ultra int8.** The Moondream fine-tune of Parakeet, quantized to int8 (about 0.7 GB instead of 2.6 GB), is a recogniser of its own in the variant picker and in the model list. The base int8 model stays the default and the fp32 Ultra stays where it is; the importer no longer takes the base int8 files for the Ultra ones or the other way round, though their sizes are nearly the same.
- **Direct Google Gemini TTS and Batch.** Choose Google alongside local voices and OpenRouter, with a separate API key and a live TTS model list. Batch runs use the `rust-genai` SDK and persist their Google job name; continuing a stopped render retrieves the same paid batch. MCP exposes the key settings, model list and project usage report with audio duration, wall time and tariff-based cost estimates.
- **An experimental Linux build** (x86-64, .deb and AppImage), made by hand by the `Linux build (experimental)` workflow. "First run" downloads the Linux builds of the same engines and CUDA libraries (llama.cpp, ONNX Runtime with CUDA, BSRoformer.cpp, ffmpeg, the Higgs engine for Linux, yt-dlp with deno, faster-whisper), unpacks tar.gz and tar.xz with their library links, and keeps everything in `~/.local/share/dub-studio`. The studio checks the card through `libcuda.so.1`; local voice on Linux needs an RTX 30 or newer, since the Higgs engine for Linux is built for those cards only. Engines started by the studio end with it. The build is not tested on a real Linux desktop: fixes from people who use Linux are very welcome.
- **The number of speakers in a recording.** The launch form leaves it automatic or takes 1 to 8 people. With a number given, voices are matched across the parts of a long recording with WeSpeaker; the choice is saved and available through MCP. From [pull request #13](https://github.com/timoncool/dub-studio/pull/13) by lostintired.

### Fixed

- **Per-line Gemini voice direction.** The renderer forwards `tts_style` as speech metadata and includes it, the provider and request mode in take cache keys. Style instructions are never prepended to spoken dialogue.
- **A video in a language Parakeet does not know** no longer comes out undubbed. Parakeet transcribes 25 European languages; on Chinese it heard one word in minutes of speech. With Auto as the source, a run where the voice is heard but almost no words stops and says to pick the source language (picking one outside Europe switches recognition to Whisper); with such a language set while Parakeet is selected, for example from an agent, the analysis says to choose Whisper.
- **Recognition on parakeet-rs 0.4.0:** repeated words keep their timestamps, and diarization no longer fails on some recording lengths.
- **Long recordings are transcribed in windows** of about 90 seconds cut at pauses; one pass over more than about ten minutes failed with a broadcast error or ran out of memory (#4, #9, #11).
- **Speaker labels of a long recording.** With a number of voices given, continuous diarization can be turned on with `DUB_STUDIO_DIAR_CONTINUOUS=1`: the model keeps its state across the whole track, and the results of this mode have a cache of their own. It needs memory for the whole recording. From pull request #13 by lostintired.

## 2026-10-01 — 4.0.0

### Added

- **An MCP server inside the studio.** An AI agent (Claude Code, Cursor, Codex and others) connects to
  `http://127.0.0.1:8793/mcp` and drives the whole studio: makes projects of your videos, analyzes them,
  edits the transcript and the translation line by line, casts the voices, renders, exports more
  languages and saves the result. The Settings section **Agent (MCP)** shows whether an agent is
  connected and gives the command for Claude Code and the config for other clients.
- **One call for one result.** An agent gets a file's transcript, translated subtitles, a dubbed video,
  the voice and the background apart or the text in the picture with a single tool; a second call for
  the same file answers from the finished project. Subtitles are written as SRT, WebVTT, JSON with word
  timings or ASS styled as the render burns them.
- **The agent works in the studio's window while you watch.** It opens a project in the editor, selects
  and edits lines, cuts and joins them, moves them on the timeline, restyles the subtitles and switches
  their languages, shortens lines to fit, picks and pins takes, edits the glossary, plays the dub and
  starts the export; every step is highlighted and signed «Agent: …». It can also record a voice from
  your microphone, open the models folder and save text files into a project. It sees the window as a
  picture and as a list of controls; a key or a password field reads only as filled or empty. What an
  agent or another window saves appears at once, and undo never writes over it.
- **Cut and join lines** in the editor: scissors at the playhead and join with the next line; the
  words, the texts and a line's own subtitle are divided or joined with them.
- **Jobs you can stop and continue.** Every long task shows its step and has **Cancel**; a task stopped
  by an error, a crash or closing the app is continued with **Continue** from where it stopped: the
  finished stages and the already voiced lines are taken from the project, not made again (issue #2).
- **Parakeet Ultra**, a fine-tuned speech recogniser with fewer errors (a download in the model
  settings), and **Nemotron 3 Diarization**, which tells apart up to 8 speakers.
- **A model manager.** Downloads run beside the jobs and continue after a restart; every file is checked
  against its pinned SHA-256; the disk space is checked first; downloaded models can be removed; the
  settings show whether the NVIDIA driver can run CUDA 13.
- **Translation and reading the frames each by its own provider**: the studio's Gemma, a local
  OpenAI-compatible server (Ollama, LM Studio, vLLM, llama-server) or OpenRouter with the price and the
  context of every model. The OpenRouter key and the proxy password are kept out of the settings files.
- **Proxy in three modes** (as in Windows, your own, none) for model downloads, the cloud and updates;
  HTTP, HTTPS, SOCKS5 and SOCKS4, a seller's `host:port:login:password` works as it is.
- **Settings in sections** with **About**, a screen of **all projects** with search, sorting and
  filters, and the start form's choices kept by the studio for every window.
- **Align imported subtitles to the speech**: a switch for SRT/ASS in the video's language; it holds a
  frame rate drift and cut pieces.
- **What's new** window with the release notes, and a README on six languages with every download,
  what runs where, troubleshooting and the models' licenses.
- **A video by its link.** Paste a link on the start screen (YouTube and the other sites
  yt-dlp knows), see the title, length and preview, pick the quality (best, 1080p, 720p,
  480p or audio only) and, if the site has them, its subtitles made by people: they come
  into the project as imported subtitles; when they cannot be downloaded, the video still
  comes, without them. The download runs in the background beside the dubbing jobs, survives
  a restart of the app and continues where it stopped; the downloaded video then waits on the
  start screen like a chosen file: Start processing dubs it with the settings there, Manual
  mode opens it in the editor. A video that wants a signed-in browser (age check, members, bot
  check) takes a cookies.txt; a blocked, private or DRM video says why and what to do. The
  downloader is an optional component in Settings → Models (yt-dlp with deno, pinned and
  checked by SHA-256); a newer yt-dlp is checked for once a day and used only after it
  passes its checks, and the version with an Update button is shown there. The same through
  MCP: `url_probe`, `project_create_from_url` and the `url_*` tools.
- **Subtitles in two languages.** The subtitle language is chosen apart from the dub: none, the
  original, the translation or both. With both, the translation is the main line, lit word by word
  with the dub, and the original is a second line above or below it, smaller, in its own color and
  opacity — in the preview, the burned video, SRT and WebVTT (two lines in one subtitle) and as
  separate MKV tracks with their language. In a dub, «original» now shows the original words, not
  the dubbed translation. Lines follow Netflix's rules: at most 42 characters, and a subtitle longer
  than 7 seconds is split at a word. The same through MCP: `subtitles_content_set`.
- **Will the line fit?** Every line of the editor and the transcript shows whether its translation
  fits its slot, is tight or does not fit, judged by the voice's own pace; a counter and a filter
  find the lines that do not fit. **Shorten to fit** rewrites one line or all of them with the
  translation model by the real length of the voiced phrase, and the render can do it by itself
  (Settings: shorten the translation when a phrase does not fit). The same through MCP:
  `segment_shorten`.
- **A line's takes.** The last five voicings of every line are kept: listen to them, pick another one
  without voicing again, go back to an earlier one with its text, or pin one so that a new render
  keeps it. The same through MCP: `takes_list`, `take_select`, `take_pin`.
- **A glossary for the project and the series.** Names, terms and brands with their translation or
  «do not translate», how the voice says them, and how speech recognition misspells them (the
  analysis corrects it). **Collect from text** proposes candidates for you to confirm; the glossary
  goes to and from TSV, is saved to a series' casting profile and comes into the next episode's
  analysis. When the glossary changes after the translation, the window says the translation is out
  of date and makes it again. Replacing a word of a recognised line in the editor offers to add the
  term. The same through MCP: `glossary_get`, `glossary_set`, `glossary_extract` and
  `series_glossary_*`.

### Changed

- The studio answers on the fixed port **8793**, and a second launch brings the open window forward
  instead of starting another studio.
- Nothing the studio starts outlives it: separation, recognition, translation and ffmpeg end with the
  app, however it is closed.
- Subtitle words light up by the dub's own speech in the word-by-word presets, and the dub's phrases are
  placed where they really sound.
- Peaks of a phrase are lowered by a look-ahead limiter instead of being clipped, and the mix is kept
  uncompressed until the one final encoding.
- Phrases that speech recognition invents over music and silence ("Thanks for watching", subtitle
  credits) are hidden from the dub and the subtitles and can be brought back in the editor.
- Punctuation stays with its word in the transcript and the subtitles ("uniform?", not "uniform ?").
- The OpenRouter helper program is gone: the studio talks to OpenRouter itself.
- **Less speeding up of dubbed lines.** The silence the voice leaves around a line is cut before
  the line is fitted to its slot, and long pauses inside it shrink when it would not fit
  otherwise. A line that fitted with its silence is placed shorter than its slot, not slowed down.
  The render log says how much was cut and how many lines stayed within the speed-up limit thanks
  to it. Projects dubbed earlier with the studio's own voice engine voice their lines once more on
  the next render, with the new references.
- **Cloned voices keep their high frequencies.** A cloned voice's reference is cut from the
  separated vocals in full band instead of 16 kHz, its edges fall on pauses between words and its
  transcript is exactly the words it contains. Only when neither the analysis nor the render
  separated the voice does it come from the original mix, and the render log says so.
- **Voices made from a speaker are full band too.** They are cut from the project's separated vocals
  the same way; when the line cannot be separated from the music, making the voice fails instead of
  saving it with the music, and the status line says why: that the vocal separation engine is not
  installed and where to install it, or what the engine answered.
- **Translation is checked line by line.** Where the server holds it — the studio's Gemma, OpenRouter
  models with structured outputs, a local server that accepts it — the model answers in a strict JSON
  format, and every line is checked: its language, a copy of the source, its length against the
  slot, loops, a cut-off answer and the glossary's terms. A line that fails is asked again in a
  smaller batch; a failure a smaller batch cannot cure (the network, a refused key, an empty answer)
  stops the translation with its reason.
- **The voice says only what is meant to be heard.** Sound tags ([music], (laughs), \*sigh\*), speaker
  labels, markup and repeated loops are taken out of the text before it is voiced, and the glossary's
  pronunciations are applied; a line left without words stays silent, and the editor says why.
- A dot after an abbreviation, an initial or in a decimal number no longer ends a transcript line, and
  a line where the speaker changes is cut at that word.

### Fixed

- A translation that did not happen (no model, the local server down, most lines left as they were)
  now stops the analysis with the reason instead of dubbing the video in its own language.
- Translation on the new llama.cpp: a whole frame fits the micro-batch, and the server's log is kept in
  `logs/llama-server.log`.
- A short clip with two people is no longer merged into one speaker, and casting no longer splits two or
  three people into five characters.
- The header no longer stays on "Downloading models…" after the download finished.
- Saved subtitles leave out hidden lines and the lines that keep the original speech, and use a line's
  own subtitle text, as the burned subtitles do.
- Deleting a casting profile asks in the studio's own dialog and shows why it failed instead of
  silently keeping the profile.
- **Sound no longer drifts from the picture on clips with broken timestamps.** Audio is read by
  its timestamps, with gaps filled by silence, so on screen recordings, phone clips and remuxed
  files the recognition, the dub and the subtitles stay in sync to the end.
- **The extra voices list shows the whole catalog.** It stopped at the first 500 voices of
  the dataset.
- **Voice downloads are checked.** The voice pack and the extra voices come from a pinned
  revision; the pack and every voice are checked against their SHA-256 before they are kept,
  and a broken download no longer leaves a half file in the library.

## 2026-08-06 — 3.1.1

### Fixed

- **Export no longer fails on ffmpeg 8.** Burning subtitles stopped with
  `Unrecognized option 'filter_complex_script'` on ffmpeg 8.x when on-screen text was
  translated in a clip of several minutes; the option the app used was removed in ffmpeg 8.0.
  The right option is now picked for the installed ffmpeg version, and a test guards future
  ffmpeg updates. Thanks to @nevoin for the detailed log in #1.

## 2026-08-06 — 3.1.0

The whole release is the work of Serega (SilentBob), who took the sources, improved dubbing
quality, fixed bugs and sent the code. Thank you!

### Added

- **Multi-take selection.** Three takes of every phrase with different variability are
  synthesized and the one whose natural rhythm fits the slot best is kept: less artificial
  speed-up. A switch in Settings, off by default (slower, better).
- **Emotional reference of the scene.** A micro-reference of the original voice is taken from
  the current second of the clip, so the dub keeps the actor's delivery (shout, whisper,
  laughter, anger, irony) without losing the timbre; it is skipped for a voice from the
  library. On by default.
- **Dynamic speech rate.** The text density (characters per second) sets the pace so the
  phrase fits its subtitle window. On by default.
- **Two-way time stretching.** Phrases are also softly stretched (up to +15 %) without a change
  of pitch, which removes dead silence after short lines.
- **Phrase duration control (Stretch QC)** for the timing limits and the maximum stretch, with
  drift compensation on dense dialogue. On by default.
- **A 10 ms crossfade** at the edges of every segment removes clicks between phrases.
- **Breaths between phrases**: a quiet natural breath is inserted into pauses of 0.4-1.8 s.
  Off by default.
- **Text check through ASR**: what was actually spoken is compared with the translation using
  the local Whisper. Off by default, because turning it off makes synthesis noticeably faster.
- **A full subtitle editor**: translated text, original text and speaker assignment;
  drag-and-drop of the start and end of a phrase on the timeline with magnetic snapping to the
  peaks of the waveform and the neighbours' edges; import of `.srt` / `.ass` with their timing;
  saving subtitles with a "Save as" dialog; a manual project mode for subtitle work.

### Changed

- **The dub is never replaced by the original.** Short lines, shouts and chorus phrases used to
  fall back to the original track after a bad synthesis; the generated dub now always stays on
  the timeline and a defective phrase is re-synthesized down a ladder of variability.
- Deleted and hidden phrases are no longer re-synthesized, which saves GPU time on export.
- Regenerating one phrase resets the cache of that phrase only.
- The log shows how many phrases actually go to synthesis.

### Fixed

- **ffmpeg timeout on long videos**: a hard-coded limit replaced the calculated one.
- **Chinese, Japanese and Korean speech** was detected wrongly: the detector required at least
  four words separated by spaces, which CJK text does not have.
- A phrase with no overlap with any speaker goes to the nearest speaker in time, not always to
  the first.
- The emotional reference overwrote files in multi-take and did not turn off for a voice from
  the library.
- The action log froze during long synthesis and rendering.
- The settings list scrolls as a whole under a fixed header.

## 2026-07-28 — 3.0.4

### Added

- **Cloud voices in casting.** With cloud voice-over (OpenRouter) on, casting and auto-casting
  work with cloud voices: each character gets a cloud voice, picked by gender, instead of
  a forced local clone.

### Changed

- **Audio quality no longer degrades.** In the subtitles, transcript and multi-track exports
  the original audio track is kept as it is (channels including 5.1, sample rate and bitrate
  untouched; it used to be mixed down to stereo and recompressed); a dub is assembled at a
  high bitrate.

### Fixed

- **Whisper on the GPU really runs on the GPU.** It silently ran on the CPU for lack of CUDA
  libraries; the app now downloads cuBLAS and cuDNN for it.

## 2026-07-23 — 3.0.3

### Fixed

- **SOCKS5 proxy.** The Proxy tab of 3.0.2 failed with "Enable feature socks-proxy" on SOCKS
  proxies; SOCKS4 and SOCKS5 work now. A SOCKS proxy is entered with its scheme:
  `socks5://host:port`.

## 2026-07-22 — 3.0.2

### Added

- **A proxy server.** A Proxy tab in Settings sends all of the app's outgoing traffic (model
  downloads and OpenRouter requests) through an HTTP, HTTPS or SOCKS5 proxy, with a Check
  button that tells whether Hugging Face and OpenRouter answer through it.

### Changed

- **Switching from Transcript to Dub, Subtitles or Voice-over is instant**: the finished
  transcript is reused and only the translation runs, where the whole analysis used to start
  again.

## 2026-07-22 — 3.0.1

### Fixed

- **Character casting works again.** The face and voice recognition models were missing from
  the installer of 3.0.0, so casting saw no faces and put every line on one speaker. They are
  downloaded now.
- **GPU acceleration no longer fails.** Without cuFFT, diarization and speech recognition on
  the GPU stopped with "CUDA execution provider is not enabled in this build"; cuFFT now comes
  with the CUDA runtime and the portable build.
- **Missing models are fetched on demand**: switch a feature on, and its models are downloaded
  before the dub starts.

## 2026-07-21 — 3.0.0

### Added

- **Character casting (beta).** A character is a face plus a voice: faces are gathered across
  the video, the same face is recognized and bound to a speaker by co-occurrence of lines, and
  the clearest frame becomes the avatar. The casting profile is saved for the whole series, so
  the next episode applies the same voices to the same characters. A Real faces / Cartoon and
  anime switch selects the detection.
- **OpenRouter as a cloud provider**, chosen per stage next to the local engine: translation
  and vision (Gemma or OpenRouter), voice-over (Higgs or OpenRouter), speech recognition
  (Parakeet, Whisper or OpenRouter). Models and voices come from the live OpenRouter catalogue,
  the key is stored locally and checked with one button, the cost of a run is shown, and
  requests run in 1-16 parallel streams. Everything cloud is off by default.
- **Any engine on any device.** Separation, diarization and recognition each run on the GPU or
  on the CPU on their own, in any combination; a CPU build of the separation engine is
  downloaded for that.
- **Auto-casting of cloud voices (beta)** by the speaker's gender and the dub language, from
  a built-in reference of 271 voices of 12 providers.
- **Hardware presets**: the GPU and VRAM are detected and a preset is recommended (RTX 5090,
  RTX 4090, 16, 12 and 8 GB, Custom, cloud). With cloud selected on the first run the heavy
  local models stop being required and are not downloaded.
- **Background ducking** under the voice and the **blur plate under subtitles** became options.

## 2026-07-18 — 2.7.0

### Added

- **Library voices at the start**: lists of male and female voices taken from a folder; after
  the analysis each speaker's gender is detected and voices are handed out by priority, an
  unset gender is cloned.
- **Translation style**: Normal, Technical, Literary and Colloquial presets plus an
  instruction of your own.
- **Keeping the original audio track** on export as a second track next to the dub, in MP4 or
  MKV, with language and title metadata.
- **Keyboard shortcuts** for playback, seeking, volume and full screen, a seek slider with a
  timecode under the editor preview, and a Back button from the transcript window.
- The original's volume slider under a voice-over is on the start screen and in batch mode;
  the new default is -12 dB.

### Changed

- **Ducking without seesaw**: the background is lowered along a deterministic envelope built
  from the exact phrase timing, and pauses shorter than 1.6 s do not raise the music.
- **Steadier speech rate**: the speed-up cap went from x2.0 to x1.25, and translation gets
  a length budget so it does not swell.
- The dub is 8-10 LU above the background, the broadcast norm.
- A clean start screen: only the file, languages, voice-over mode and Start are visible, the
  rest is in collapsible sections.

### Fixed

- A hard timeout on mixing with ducking prevents a hung worker on a many-hour file.
- Speaker gender is detected by a normalized cross-correlation without octave errors.

## 2026-07-17 — 2.6.0

### Added

- **Automatic quality control of the voice-over.** Voice references are chosen by speech
  density and each is checked by transcription, so shouts, noise and empty clips do not get
  into references; every synthesized phrase is recognized and, if it does not match the
  translation, re-synthesized with other parameters and an alternative reference.
- **Long videos**: a 90-minute film is analyzed in about five minutes, three hours in about
  eighteen; separation and diarization switch to windowed processing and their memory does not
  grow with the length.
- An optional per-stage **benchmark** (time, GPU and VRAM) in Settings, off by default.

### Changed

- **Sound as in a real dub**: the voice is always audible over the background (the music
  ducks only under phrases and lives at 100 % in pauses) and the dialogue is level across the
  whole film (per-phrase EBU R128 normalization to -14 LUFS).
- The pipeline is separation, diarization, recognition, so the transcript and references are
  built on the clean vocal (+4 % recognition accuracy).
- Steps that really run are the only ones shown, and the status line shows the recognition
  engine actually in use.

### Fixed

- A video build that hung forever on hundreds of subtitle plates (the Windows command-line
  length limit) and hard timeouts on every ffmpeg call.
- A cap on the length of TTS generation: a synthesis that ran away for tens of seconds is
  excluded, and the VRAM peak fell from 24 GB to 6.5 GB.

## 2026-07-16 — 2.5.1

### Changed

- More subtitle fonts.
- The top bar holds the mode buttons and Export, the action log sits in the centre, and the
  status line shows the whole engine stack (ASR, translation and vision, TTS, separation,
  diarization, OCR).
- The header of the phrase list (tabs and selection bar) stays in place while scrolling, and
  the speaker picker is shown only on the active phrase.
- The window title carries the version.

## 2026-07-16 — 2.5.0

### Added

- **Import of ready-made subtitles** (`.srt`, `.ass`, `.ssa`): text and timing come from the
  file instead of automatic recognition, and speakers are assigned by diarization. Tick
  "subtitles already in the target language" and translation is skipped too.
- **Search in long lists**: voices and the 100+ languages are filterable inputs, languages
  also by their name in the interface language and by code.

## 2026-07-16 — 2.4.1

### Fixed

- A desync of the dub after a manual edit of a phrase's timing.
- A preview deadlock when the video or project changed.
- A hang of the progress of a multi-language export.
- A title no longer stays in a foreign language when translation fails.
- Hiding the console no longer touches a shared terminal.

## 2026-07-16 — 2.4.0

### Added

- **Multi-language export.** The arrow next to Export sends one video into several languages
  at once; every language keeps the subtitle layout, styles, blur boxes and the cloned voice,
  and only the text is translated and re-voiced.
- **Subtitle timing edit**: start and end fields for the active phrase.
- **Add a speaker** in the Voice panel or right in a phrase row, for voices recognition did not
  find.
- **Recent projects** on the start screen with preview frames.
- Hints next to options and a window icon in Alt+Tab and the taskbar.

## 2026-07-16 — 2.3.6

### Changed

- **A fast live preview.** The preview follows the sound at the real speed of the server, with
  frames dropped but smooth and in sync: a new frame is requested when the previous one has
  loaded, frames are JPEG, and big videos are rendered smaller while playing. Export is
  unchanged.

## 2026-07-16 — 2.3.5

### Added

- **Audio-only mode.** An audio file (WAV, mp3, flac, m4a, ogg) is voiced into a WAV, singly or
  as a batch.

### Fixed

- The preview played the old voice-over after "regenerate all"; it now plays the newest.

## 2026-07-15 — 2.3.4

### Changed

- Detection of on-screen text (OCR) is off by default, so a dub without subtitles does not
  spend minutes scanning frames.

### Fixed

- "Download all" no longer loops at 100 %: the check of installed weights tolerates a small
  drift of file sizes on Hugging Face.
- OCR cleans its temporary frames folder.
- The version in the header is right after an overlay update of the portable build.

## 2026-07-15 — 2.3.3

### Fixed

- Export no longer re-voices a finished dub after a single phrase was edited.

## 2026-07-15 — 2.3.2

### Added

- **Export of SRT and TXT** written directly to a file, and every save or export opens the
  file manager with the file selected.
- The app version in the header, an updated help and donation text.

### Changed

- Editing one phrase (regenerate, delete, hide, gain) rebuilds only what it touches, and the
  separated vocal is cached.
- Detection of on-screen text is a checkbox.

## 2026-07-15 — 2.3.1

### Added

- **100+ dub languages** (the full Whisper set, up from 30): Whisper recognizes the source in
  99 languages, Gemma translates, Higgs Audio voices with the cloned voice. A source outside
  the 25 European languages of Parakeet switches ASR to Whisper with a notice.
- **Your own phrases**: a + phrase button in the transcript adds a line voiced by the speaker
  and shown in the subtitles.

## 2026-07-15 — 2.3.0

### Added

- **30 languages** of dub and subtitles (up from 6) with native names in the picker; subtitles
  in any script render out of the box.

## 2026-07-15 — 2.2.5

### Fixed

- **Resumable downloads.** A dropped connection no longer restarts a 12 GB download: a manifest
  of finished chunks lives next to the file, only the missing chunks are fetched, and data is
  written to disk before it is marked. This fixes Gemma Q8 that could not be installed.

## 2026-07-15 — 2.2.4

### Fixed

- The first-run screen hung at 100 % when the NVIDIA driver check gave a false negative; the
  driver no longer blocks entering the app.
- The dub drifted out of sync after a segment was edited or deleted; the voice-over cache is
  now kept by segment id.
- The no-subtitles mode is really clean and a click on a mode no longer revives disabled
  subtitles.
- A float16 Whisper quantization on the CPU no longer breaks transcription; the engine, model
  and quantization are kept between runs.
- The portable build contains the `.exe` again.

### Added

- Visible **Performance** controls: the Gemma prefill batch and the clone reference length, for
  machines with 32 GB of RAM.

## 2026-07-15 — 2.2.3

### Added

- **Whisper as an alternative ASR engine** ([Purfview faster-whisper
  standalone](https://github.com/Purfview/whisper-standalone-win)): runs on the CPU out of the
  box, in sizes tiny to large-v3-turbo and several quantizations.
- **Composable modes**: independent switches for audio (original, dub, voice-over, transcript),
  subtitles (none, original, translated), burn-in and funny remix, in any combination, also in
  batch and in the editor.

## 2026-07-15 — 2.2.2

### Fixed

- **Switching models works**: downloaded alternative quantizations of Higgs, Roformer,
  Parakeet and Gemma are applied at every generation, without a restart.
- **Drag-and-drop of files** works again.

## 2026-07-14 — 2.2.1

### Added

- Karaoke play-along in the transcript mode.

### Fixed

- Alternative models downloaded corrupted from Hugging Face Xet storage; downloads now retry
  ranges, are validated by size and `GGUF` magic, and only then renamed.
- Processing status follows the interface language.

## 2026-07-14 — 2.2.0

### Added

- **Voice-over mode**: the translated voice over the ducked original, with the volume of the
  original adjustable in the editor.
- **Subtitles in the original language** without translation.
- All modes switch inside the editor, and the selected video has a preview on the home screen.
- Real alternative Gemma quantizations (Q5_K_M, Q6_K, Q8_0).

### Fixed

- Export no longer re-synthesizes voice-over that was already approved.

## 2026-07-14 — 2.1.0

### Added

- **Auto-update**: the app checks GitHub for a new version and installs it in one click, with
  a signature check for the installed build and a notice with a link for the portable one.
- **Drag and resize of titles right on the frame**, moving a phrase to another speaker, timing
  and alignment of titles, timing of masks.
- Models download through a shared pool of 16 connections.

## 2026-07-13 — 2.0.0

### Added

- **A fully native rewrite**: Rust and C++/CUDA engines (GGUF and ONNX) instead of Python, one
  `.exe`, every model, engine, the CUDA and VC++ runtime and ffmpeg downloaded by a button on
  the first run. Projects of the previous version open without conversion.
- **Transcript with diarization** as a screen of its own, with a one-click voice from each
  speaker.
- **Batch processing**: a queue of files run with one setup.
- **Any video format** through ffmpeg.
- Text cover-up that makes the video look as if it was made that way: a near-uniform
  background gets a solid fill of the same colour, a textured scene a blur.

### Changed

- Subtitle blur plates are exactly the size of the drawn text.
- Voices are better: a different voice lands on every speaker in pack mode, and the Higgs
  clone gets the text of its reference.

## 2026-06-23 — 1.0.0

### Added

- The first public release: a Windows installer of the Python-based app with the models
  downloaded on the first run.
