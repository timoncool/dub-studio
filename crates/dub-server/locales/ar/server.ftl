asr-windowed = التفريغ النصي على نوافذ ({ $speakers } { $speakers ->
    [one] متحدث
    [two] متحدثان
    [few] متحدثون
    [many] متحدثًا
   *[other] متحدث
})

## Separation, OCR, benchmark, casting library, cloud ASR and TTS

atomic-extract-separation-audio = استخراج الصوت بتردد 44.1 كيلوهرتز للفصل
atomic-separating = جارٍ الفصل ({ $model })
atomic-separation-failed = الفصل: { $error }
ocr-detecting-burned-text = اكتشاف النص المدمج في الصورة ({ $model })
bench-stage = ⏱ { $name }: { $seconds } ث | GPU ~{ $gpu_avg }% (الذروة { $gpu_max }%) | CPU ~{ $cpu_avg }% | VRAM { $vram } ميغابايت | العامل المحدِّد: { $bound }
bench-total = ⏱ { $label } الإجمالي: { $seconds } ث
casting-no-casting-json = لا يحتوي المشروع على casting.json (لم يُجرَ توزيع الأصوات)
casting-profile-delete-failed = تعذّر حذف ملف التوزيع { $slug }: { $error }
casting-profile-not-found = ملف التوزيع «{ $slug }» غير موجود
cloud-asr-no-key = التعرّف السحابي على الكلام مفعّل، لكن لم يُضبط مفتاح OpenRouter
cloud-asr-no-model = لم يُحدَّد نموذج OpenRouter للتعرّف على الكلام في الإعدادات
cloud-asr-failed = التعرّف السحابي على الكلام: { $error }
cloud-asr-empty = أعاد التعرّف السحابي على الكلام تفريغًا نصيًا فارغًا
cloud-tts-no-key = توليد الصوت السحابي مفعّل، لكن لم يُضبط مفتاح OpenRouter
cloud-tts-no-model = لم يُحدَّد نموذج لتوليد الصوت في الإعدادات (الإعدادات السحابية · OpenRouter)
cloud-tts-no-voice = لم يُضبط صوت لتوليد الصوت في الإعدادات (لكل نموذج أصواته الخاصة)
cloud-tts-failed = توليد الصوت السحابي: { $error }
cloud-tts-too-short = توليد الصوت السحابي: المقطع الصوتي قصير جدًا ({ $bytes } { $bytes ->
    [one] بايت
    [two] بايتان
    [few] بايتات
    [many] بايتًا
   *[other] بايت
})
cloud-tts-read-wav = تعذّرت قراءة ملف wav السحابي: { $error }

## Shared messages, compositing, downloads, dub timing, endpoints, preview frame

common-read = قراءة { $path }: { $error }
common-parse = تحليل { $path }: { $error }
common-ffmpeg-start = تشغيل ffmpeg: { $error }
compose-summary = التركيب: العناوين={ $titles } (bbox)، تمويه { $boxes } { $boxes ->
    [one] مربع
    [two] مربعين
    [few] مربعات
    [many] مربعًا
   *[other] مربع
}، sub_px={ $sub_px }
compose-taglines-no-mt = الشعارات النصية: الترجمة الآلية غير متاحة ({ $error }) -> تمويه فقط
compose-taglines-translating = الشعارات النصية: ترجمة نص بطاقة العنوان
compose-taglines-failed = الشعارات النصية: فشلت الترجمة؛ تمويه فقط
downloads-interrupted = توقّف التنزيل عند إغلاق التطبيق؛ يُحفظ ما نُزّل في .part ويُستأنف منه
downloads-nothing-to-download = لا يوجد بين المعرّفات المحددة أي مكوّن قابل للتنزيل
downloads-busy = هناك تنزيل قيد التنفيذ بالفعل
downloads-panicked = توقّف التنزيل بسبب خطأ داخلي: { $error }
downloads-thread-failed = لم يبدأ مسار التنزيل: { $error }
timing-words-not-recognized = لم يُتعرَّف على توقيت كلمات الدبلجة في { $count } { $count ->
    [one] جملة
    [two] جملتين
    [few] جمل
    [many] جملة
   *[other] جملة
} ({ $examples })؛ تُبرَز كلماتها بحسب طولها
openrouter-catalog-failed = قائمة OpenRouter: { $error }
openrouter-empty-key = المفتاح فارغ
llm-server-no-address = لم يُضبط عنوان الخادم
llm-server-no-answer = لم يردّ الخادم { $base }: { $reason }
llm-server-status = ردّ { $endpoint } بالحالة { $status }
llm-server-not-json = لم يُعد { $endpoint } بيانات JSON: { $error }
llm-server-not-model-list = لم يُعد { $endpoint } قائمة نماذج بصيغة OpenAI (لا يوجد الحقل data)
remix-start = ريمكس لـ { $count } { $count ->
    [one] جملة
    [two] جملتين
    [few] جمل
    [many] جملة
   *[other] جملة
} → { $instruction }
remix-no-llm = الريمكس: نموذج اللغة غير متاح: { $error }
remix-lines-changed = الريمكس: تغيّرت الجمل أثناء الريمكس؛ تُرك المشروع كما كان، أعد الريمكس
frame-empty-ass = ملف ASS فارغ: { $error }
frame-read-preview = تعذّرت قراءة إطار المعاينة: { $error }
frame-read-source = تعذّرت قراءة إطار المصدر: { $error }

## Glossary, hardware, job records, LLM providers

glossary-bad-format = الصيغة «{ $format }»: json أو tsv
glossary-series-unreadable = تعذّرت قراءة مسرد المسلسل: { $error }
glossary-no-text = لا نص في المشروع: يُبنى المسرد من الكلام المُتعرَّف عليه، فحلّل المشروع أولًا
glossary-lines = المسرد: { $count } { $count ->
    [one] جملة
    [two] جملتان
    [few] جمل
    [many] جملة
   *[other] جملة
} من النص
glossary-no-llm = المسرد: نموذج اللغة غير متاح: { $error }
glossary-failed = المسرد: { $error }
glossary-proposed = المسرد: اقتُرح { $count } { $count ->
    [one] مدخل
    [two] مدخلان
    [few] مدخلات
    [many] مدخلًا
   *[other] مدخل
}
glossary-series-profile-missing = ملف المسلسل «{ $slug }» غير موجود؛ لم يُطبَّق مسردها
glossary-series-slug-unreadable = تعذّرت قراءة مسرد المسلسل «{ $slug }»: { $error }
glossary-series-applied = مسرد المسلسل «{ $slug }»: { $count } { $count ->
    [one] مدخل
    [two] مدخلان
    [few] مدخلات
    [many] مدخلًا
   *[other] مدخل
}، أُضيف منها { $added } إلى المشروع
hw-no-nvidia = لا توجد بطاقة رسوميات NVIDIA
jobs-serialize-record = تعذّر حفظ job.json: { $error }
jobs-record-missing = الملف { $file } غير موجود في { $dir }
llm-llama-server-missing = لم يُعثر على llama-server ({ $path })
llm-gemma-missing = لم يُعثر على ملف Gemma GGUF ({ $path })
llm-mmproj-missing = لم يُعثر على ملف الإسقاط البصري لنموذج Gemma (mmproj) ({ $path })
llm-chat-client = عميل المحادثة: { $error }
llm-local-no-text-model = اختير الخادم المحلي ({ $url }) للترجمة، لكن لم يُحدَّد نموذج
llm-local-no-vision-model = اختير الخادم المحلي ({ $url }) للرؤية، لكن لم يُحدَّد نموذج
llm-local-client = عميل الخادم المحلي: { $error }
llm-local-label = الخادم المحلي { $url } · { $model }
llm-openrouter-no-key = اختير OpenRouter، لكن لم يُضبط مفتاح
llm-agent-label = الوكيل (MCP)
llm-agent-no-port = منفذ الخادم غير معروف بعد؛ حاول مرة أخرى بعد لحظات
llm-agent-absent = نموذج اللغة هو الوكيل المتصل، لكن لا يوجد وكيل متصل الآن: اربط وكيلًا (الإعدادات ← الوكيل) أو اختر مزود خدمة آخر لنموذج اللغة
llm-agent-no-answer = لم يردّ الوكيل خلال { $minutes } د
llm-openrouter-no-text-model = اختير OpenRouter للترجمة، لكن لم يُحدَّد نموذج
llm-openrouter-no-vision-model = اختير OpenRouter للرؤية، لكن لم يُحدَّد نموذج
llm-openrouter-not-text = نموذج OpenRouter { $model } لا يردّ بنص؛ اختر نموذجًا آخر للترجمة
llm-openrouter-not-vision = نموذج OpenRouter { $model } لا يقبل الصور؛ اختر نموذج رؤية
llm-vision-missing = لا يوجد ({ $reason })
llm-pair = الترجمة: { $text }؛ الرؤية: { $vision }

## Media tools and OCR

common-ffmpeg-exit = رمز خروج ffmpeg { $code }:
    { $tail }
media-ffprobe-start = تعذّر تشغيل ffprobe: { $error }
media-unreadable = تعذّرت قراءة { $file } كفيديو أو صوت: الملف تالف أو لم يكتمل تنزيله (ffprobe: { $stderr })
media-ffprobe-no-streams = ffprobe: لا توجد مسارات
media-no-streams = لا يحتوي الملف المُدخل على مسار فيديو ولا مسار صوت
media-no-duration = تعذّر تحديد المدة
media-no-wav = لم ينشئ ffmpeg ملف wav
media-ffmpeg-hung = لم ينتهِ ffmpeg خلال { $seconds } ث وأُنهي قسرًا (توقف عن الاستجابة)
media-ffprobe-duration-exit = رمز خروج ffprobe عند قراءة المدة { $code }
media-env-filter-script = سكربت مرشّح الغلاف: { $error }
media-no-sample-rate = { $path }: تعذّرت قراءة معدل العينات ({ $stderr })
ocr-no-blur = { $error }؛ بلا تمويه
ocr-models-missing = لم يُعثر على نماذج OCR
ocr-detection-failed = فشل اكتشاف النص عبر OCR ({ $error })
ocr-summary = OCR: { $regions } { $regions ->
    [one] منطقة
    [two] منطقتان
    [few] مناطق
    [many] منطقة
   *[other] منطقة
}، { $localize } للترجمة، { $bands } { $bands ->
    [one] نطاق
    [two] نطاقان
    [few] نطاقات
    [many] نطاقًا
   *[other] نطاق
}، sub_y={ $sub_y }

## Hardware presets

common-write = كتابة { $what }: { $error }
preset-rtx5090-title = RTX 5090 (32 غيغابايت)
preset-rtx4090-title = RTX 4090 (24 غيغابايت)
preset-top-subtitle = أعلى جودة: أعلى مستويات التكميم محليًا
preset-gpu16-title = GPU بسعة 16 غيغابايت
preset-gpu16-subtitle = جودة عالية (4080/4070 Ti وما يماثلها)
preset-gpu12-title = GPU بسعة 12 غيغابايت
preset-gpu12-subtitle = متوازن (3060/4070 وما يماثلها)
preset-gpu8-title = GPU بسعة 8 غيغابايت
preset-gpu8-subtitle = اقتصادي: مستويات تكميم خفيفة (3060 Ti/4060)
preset-weak-nvidia-cloud-title = بطاقة NVIDIA ضعيفة + السحابة
preset-weak-nvidia-cloud-subtitle = الأعمال الثقيلة (الترجمة والرؤية وتوليد الصوت) في OpenRouter، والفصل والتعرّف على الكلام على بطاقة الرسوميات لديك
preset-cloud-title = CPU + السحابة (بلا NVIDIA)
preset-cloud-subtitle = الأعمال الثقيلة في OpenRouter والأعمال المحلية على المعالج؛ يعمل دون بطاقة رسوميات (يلزم مفتاح)
preset-custom-title = مخصص
preset-custom-subtitle = سأضبط كل إعداد بنفسي
preset-reason-no-gpu = لم يُعثر على بطاقة رسوميات NVIDIA، لذا اختير وضع «CPU + السحابة»: الأعمال الثقيلة في OpenRouter والأعمال المحلية على المعالج (أبطأ لكنه يعمل)
preset-reason-top-card = اكتُشفت { $gpu }: أعلى مستويات التكميم
preset-reason-by-vram = { $gpu } · { $vram } غيغابايت VRAM: { $preset }
preset-reason-low-vram = { $gpu } · { $vram } غيغابايت VRAM، وهي قليلة على النماذج المحلية؛ السحابة أكثر موثوقية
preset-unknown = إعداد مسبق غير معروف: { $id }

## Service port, shortening, frontend, launch defaults

common-corrupt = { $path } تالف: { $error }
common-create-dir = المجلد { $path }: { $error }
service-bad-port = { $value }: ليس رقم منفذ (المتوقع 1..65535)
service-exe-path = مسار ملف الخدمة التنفيذي: { $error }
service-request-not-sent = قُبل الاتصال لكن لم يُرسل الطلب: { $error }
service-no-health-answer = قُبل الاتصال لكن /health لم يردّ: { $error }
service-not-http = الردّ ليس HTTP
service-health-status = خادم HTTP؛ ردّ /health بالرمز { $code }
service-health-not-dub-studio = خادم HTTP؛ لم يردّ /health بمحتوى Dub Studio
service-health-not-json = خادم HTTP؛ لم يردّ /health بـ JSON
service-health-no-fields = يعرّف /health نفسه باسم { $app }، لكن دون حقول الخدمة: { $error }
service-other-app = تطبيق آخر ({ $app })
service-health-no-app = خادم HTTP؛ /health بلا اسم تطبيق
service-port-reserved = لا يمنح النظام هذا المنفذ مع أن أحدًا لا يقبل الاتصالات عليه (قد يكون ضمن نطاق تحجزه Windows: { $command })
service-port-dub-studio = يعمل عليه Dub Studio { $version } ({ $executable })
service-port-other = تحتجزه عملية أخرى: { $what }
service-port-busy = المنفذ 127.0.0.1:{ $port } مشغول منذ { $seconds } ث: { $who }. الخطأ: { $error }.

    أغلق البرنامج الذي يحتجزه، أو اضبط منفذًا آخر عبر متغير البيئة { $env } (مثلًا { $env }={ $other_port }).
shorten-line-done = الاختصار { $n }/{ $total }: عدد الأحرف من { $from } إلى { $to }
shorten-line-rejected = الاختصار { $n }/{ $total }: لم يُقبل الردّ ({ $reason })
shorten-line-no-answer = الاختصار { $n }/{ $total }: لم يردّ نموذج اللغة: { $error }
shorten-auto-start = { $count ->
    [one] جملة واحدة تتجاوز
    [two] جملتان تتجاوزان
    [few] { $count } جمل تتجاوز
    [many] { $count } جملة تتجاوز
   *[other] { $count } جملة تتجاوز
} المدة المتاحة؛ تُختصر الترجمة ويُولَّد الصوت لهذه الجمل فقط
shorten-higgs-unloaded = يُفرَّغ Higgs من الذاكرة أثناء اختصار الترجمة
shorten-auto-no-llm = تُخطّي اختصار الترجمة: نموذج اللغة غير متاح: { $error }
shorten-none-shortened = الاختصار: لم تصبح أي جملة أقصر (عدد الجمل: { $count })؛ تبقى بصوتها الحالي
shorten-done = اختُصرت { $count } من { $total } { $total ->
    [one] جملة
    [two] جملتين
    [few] جمل
    [many] جملة
   *[other] جملة
}
shorten-nothing = لا شيء يُختصر: كل جملة تناسب المدة المتاحة لها
shorten-no-llm = الاختصار: نموذج اللغة غير متاح: { $error }
shorten-start = اختصار { $count } { $count ->
    [one] جملة
    [two] جملتين
    [few] جمل
    [many] جملة
   *[other] جملة
}: { $provider }
shorten-all-failed = فشل الاختصار: لم يردّ نموذج اللغة على أي جملة ({ $id }: { $error })
spa-not-built = واجهة التطبيق غير مبنية
settings-bad-speaker-count = speaker_count: المتوقع عدد صحيح من 0 إلى { $max } (0 يعني تلقائيًا)
settings-bad-vo-gain = vo_gain_db={ $value }: المتوقع رقم من { $min } إلى { $max } ديسيبل
settings-bad-src-lang = src_lang={ $value }: ليس رمز لغة ولا "auto"
settings-bad-tgt-lang = tgt_lang={ $value }: ليس رمز لغة
settings-bad-casting-ref = casting_ref={ $value }: ليس معرّف ملف توزيع أصوات
settings-style-too-long = tr_style_custom أطول من { $max } حرفًا
settings-too-many-slots = { $name }: أكثر من { $max } خانة
settings-unknown-field = حقل غير معروف في إعدادات التشغيل الافتراضية: { $key }
settings-read-failed = قراءة إعدادات التشغيل الافتراضية: { $error }
settings-patch-not-object = يجب أن يكون جسم PATCH /settings/launch كائنًا من الحقول
settings-write-failed = كتابة إعدادات التشغيل الافتراضية: { $error }

## Takes, translation, TTS text, MCP arguments

takes-delete-old = تعذّر حذف التسجيل القديم { $path }: { $error }
takes-missing = التسجيل { $take } غير موجود في سجل الجملة { $line }
translate-no-vision = لم يُحدَّد نوع المحتوى: الرؤية غير متاحة ({ $error })
translate-subs-already-translated = الترجمة النصية باللغة الهدف بالفعل -> لا ترجمة آلية (توليد الصوت فقط)
translate-transcribe-only = تفريغ نصي: الهدف=نص المصدر، بلا ترجمة
translate-same-language = اللغة نفسها -> لا ترجمة آلية (الهدف=المصدر)
translate-no-llm = فشلت الترجمة: نموذج اللغة غير متاح: { $error }
translate-ctx-pass = تمريرة السياق: تخطيط الصورة والمشهد عبر الرؤية + ترجمة التفريغ النصي
translate-failed = فشلت الترجمة: { $error }
translate-untranslated = فشلت الترجمة: بقيت { $left } من { $total } { $total ->
    [one] جملة
    [two] جملتين
    [few] جمل
    [many] جملة
   *[other] جملة
} باللغة المصدر (التفاصيل في السجل وlogs/llama-server.log)
translate-untranslated-auto = فشلت الترجمة: بقيت { $left } من { $total } { $total ->
    [one] جملة
    [two] جملتين
    [few] جمل
    [many] جملة
   *[other] جملة
} باللغة المصدر؛ إن كان الكلام في الفيديو باللغة الهدف أصلًا، فاضبط اللغة الأصلية ولا حاجة إلى ترجمة (التفاصيل في السجل وlogs/llama-server.log)
translate-done = اكتملت الترجمة: الجمل { $done }/{ $total }، العناوين={ $titles }
translate-left-untranslated = بقيت { $left } من { $total } { $total ->
    [one] جملة
    [two] جملتين
    [few] جمل
    [many] جملة
   *[other] جملة
} باللغة المصدر (التفاصيل في logs/llama-server.log)
translate-coverage-retry = تغطية الترجمة: { $count } { $count ->
    [one] جملة
    [two] جملتان
    [few] جمل
    [many] جملة
   *[other] جملة
} بلا ترجمة؛ تُترجم من جديد
translate-coverage-failed = تغطية الترجمة: فشلت إعادة الترجمة ({ $error })
translate-coverage-left = تغطية الترجمة: عدد الجمل الباقية بلا ترجمة: { $count }
tts-silent-after-cleanup = لم يبقَ كلام بعد تنظيف النص، فيُترك صمت: { $count } { $count ->
    [one] جملة
    [two] جملتان
    [few] جمل
    [many] جملة
   *[other] جملة
} ({ $lines })
tts-markup-ignored = لا يقرأ محرك الصوت هذا الترميز فأُزيل: { $count } { $count ->
    [one] جملة
    [two] جملتان
    [few] جمل
    [many] جملة
   *[other] جملة
} ({ $lines })
mcp-bad-speaker-count = speaker_count: المتوقع عدد صحيح من 0 إلى { $max }
mcp-speakers-without-diarize = لا يتفق speaker_count الأكبر من 1 مع diarize=false

## Routes: projects, voices, setup, translation, export, jobs, alignment

project-serialize = تعذّر حفظ project.json: { $error }
project-delete-failed = تعذّر حذف المشروع { $path }: { $error }
project-delete-in-use = ملف من المشروع قيد الاستخدام (تقرؤه النافذة أو برنامج آخر): { $error }
project-restore-exists = المشروع موجود في مكانه بالفعل.
project-restore-gone = المشروع ليس في سلة المحذوفات: أُفرغت السلة، أو لم يُحذف المشروع من هنا.
project-restore-finder = في macOS يُسترجع المشروع المحذوف من سلة المهملات في Finder: حدّده هناك واختر «إعادته».
setup-no-ids = قائمة المعرّفات ids فارغة
setup-fetching-missing = تنزيل النماذج التي لا تزال هذه الميزة بحاجة إليها…
setup-diarization-missing = لم يُنزَّل نموذج تمييز المتحدثين ({ $error })؛ يتابع التحليل دون التمييز بين المتحدثين
setup-pick-model-files = ملفات النماذج
setup-pick-models-folder = مجلد النماذج الجاهزة
setup-no-folder = لا يوجد مجلد { $path }
voices-not-found = لم يُعثر على الصوت { $name } في voices/
voice-bad-audio = { $name } ليس ملف صوت يقبله الاستوديو: WAV أو MP3 أو FLAC أو M4A أو OGG.
voices-no-vocals = لا يوجد مسار صوت بشري لقياس F0 عليه؛ حلّل المشروع أولًا
voices-speakers-changed = الأصوات بحسب الخانات: تغيّر المتحدثون أثناء قياس الصوت؛ تُرك المشروع كما كان، أعد العملية
analyze-args-not-object = معاملات التحليل: المتوقع كائن
cost-analyze = OpenRouter: أُنفق ${ $spent } على التحليل (إجمالي المستخدم ${ $total })
cost-run = OpenRouter: أُنفق ${ $spent } على التشغيل (إجمالي المستخدم ${ $total })
translate-lines-to = ترجمة { $count } { $count ->
    [one] جملة
    [two] جملتين
    [few] جمل
    [many] جملة
   *[other] جملة
} → { $lang }
translate-note = الترجمة: { $note }
translate-titles-failed = لم تُترجم العناوين ({ $error })؛ تبقى باللغة المصدر في الفيديو
translate-titles-error = ترجمة العناوين: { $error }
translate-lines-changed = الترجمة: تغيّرت الجمل أو العناوين أثناء الترجمة؛ تُرك المشروع كما كان، أعد الترجمة
export-pick-folder = مكان حفظ النتائج
export-copy-failed = تعذّر النسخ إلى { $path }: { $error }
jobs-wait-not-number = wait: المتوقع عدد من الثواني
jobs-unknown-kind = نوع مهمة غير معروف في job.json: { $kind }
jobs-not-resumable = لا يمكن استئناف مهمة من نوع { $kind }
align-no-source-text = المواءمة مع الكلام: لا تحتوي الجمل على نص باللغة الأصلية (استُوردت الترجمة النصية باللغة الهدف)
align-no-vocals = المواءمة مع الكلام: لا يوجد مسار صوت بشري في المشروع؛ حلّله أولًا
align-recognizing = المواءمة مع الكلام: التعرّف على الكلمات
align-recognition-failed = المواءمة مع الكلام: التعرّف: { $error }
align-no-speech = المواءمة مع الكلام: لم يُتعرَّف على أي كلام؛ لم تتغير التوقيتات
align-mismatch = المواءمة مع الكلام: لم تطابق الجمل الكلام (تطابقت { $share }%)؛ لم تتغير التوقيتات
align-lines-changed = المواءمة مع الكلام: تغيّرت الجمل أثناء التعرّف؛ لم تتغير التوقيتات، أعد المواءمة
align-done = تمت المواءمة مع الكلام: { $share }% من الجمل بحسب الكلمات، وعدد الجمل التي تغيّر توقيتها { $changed }؛ الإزاحة { $offset } ث

## Analysis

analyze-serialize = تعذّر حفظ { $what }: { $error }
analyze-read-model = تعذّرت قراءة النموذج { $path }: { $error }
analyze-stage-cache-unreadable = تعذّرت قراءة الذاكرة المؤقتة للمرحلة { $stage } ({ $error })؛ تُعاد الحسابات
analyze-checkpoint-not-saved = لم تُحفظ نقطة استئناف المرحلة { $stage }: { $error }
analyze-diarize-continuous = تمييز المتحدثين: المتوقع { $speakers } { $speakers ->
    [one] متحدث
    [two] متحدثان
    [few] متحدثون
    [many] متحدثًا
   *[other] متحدث
}، بتمريرة واحدة متصلة على التسجيل كله دون إعادة ضبط التسميات عند حدود الساعات
analyze-diarize-fragments = تمييز المتحدثين: المتوقع { $speakers } { $speakers ->
    [one] متحدث
    [two] متحدثان
    [few] متحدثون
    [many] متحدثًا
   *[other] متحدث
}، مع مطابقة الأصوات بين أجزاء التسجيل
analyze-wespeaker-needed = يلزم WeSpeaker لعدد محدد من المتحدثين: { $error }
analyze-align-skipped = تُخطّيت المواءمة مع الكلام: الترجمة النصية باللغة الهدف والكلام باللغة الأصلية
analyze-align-recognizing = مواءمة الترجمة النصية مع الكلام: التعرّف على الكلمات
analyze-align-recognition-failed = مواءمة الترجمة النصية: التعرّف على الكلام: { $error }
analyze-align-no-speech = المواءمة مع الكلام: لم يُتعرَّف على أي كلام؛ تبقى توقيتات الملف
analyze-align-mismatch = لم تطابق الترجمة النصية الكلام (تطابقت { $share }% من الجمل)؛ تبقى توقيتات الملف
analyze-align-done = تمت مواءمة الترجمة النصية مع الكلام: { $share }% من الجمل بحسب الكلمات، وأُزيحت البقية مع الجمل المجاورة؛ إزاحة الملف { $offset } ث
analyze-more = و{ $count } أخرى
analyze-window-plan = مسار طويل مدته { $duration } ث: خطة من { $windows } { $windows ->
    [one] نافذة
    [two] نافذتين
    [few] نوافذ
    [many] نافذة
   *[other] نافذة
} (الأولى نحو { $first } ث)؛ التعرّف على الكلام بالنوافذ غير مفعّل بعد، فيُعالج دفعة واحدة
analyze-audio-cached = الصوت من الذاكرة المؤقتة (لم يتغير المصدر)؛ يُتخطى ffmpeg
analyze-extracting-audio = استخراج الصوت (ffmpeg -> 16k أحادي)
analyze-stems-stale = أُنشئت المسارات المنفصلة من استخراج سابق؛ يُعاد الفصل
analyze-separating = فصل الصوت البشري ({ $model }): صوت نقي لتمييز المتحدثين والتعرّف على الكلام
analyze-separation-cached = الفصل من الذاكرة المؤقتة (المسارات المنفصلة جاهزة)
analyze-separation-failed = فشل الفصل ({ $error })؛ يجري تمييز المتحدثين والتعرّف على الكلام باستخدام الصوت الخام
analyze-separator-missing = لم يُعثر على { $model }؛ يجري تمييز المتحدثين والتعرّف على الكلام باستخدام الصوت الخام
analyze-compact-searching = البحث عن صمت طويل لضغطه
analyze-compact-cached = خريطة الصمت من الذاكرة المؤقتة (التسجيل المضغوط جاهز)
analyze-compact-done = ضُغط الصمت: بقيت { $left } دقيقة من { $total } دقيقة؛ فترات التوقف التي تتجاوز دقيقة: { $pauses }
transcript-pause = — توقف { $minutes } دقيقة —
analyze-compact-skipped-short = تُخطّي ضغط الصمت: سيقتطع { $cut } ث فقط، أقل من { $min } ث — يجري التحليل على التسجيل الأصلي
analyze-compact-skipped-subs = تُخطّي ضغط الصمت: توقيتات الترجمة النصية المستوردة مضبوطة على التسجيل الأصلي
analyze-diarizing = تمييز المتحدثين ({ $model })
analyze-diarization-cached = تمييز المتحدثين من الذاكرة المؤقتة
analyze-diarization-count-failed = تمييز المتحدثين بعدد محدد: { $error }
analyze-diarization-failed = فشل تمييز المتحدثين ({ $error })؛ يتابع العمل بمتحدث واحد
analyze-diarization-model-missing-count = لم يُعثر على نموذج { $model }: لا يمكن تطبيق العدد المحدد من المتحدثين
analyze-subs-no-diarization = الترجمة النصية: لا تمييز للمتحدثين (الفيديو كله قطعة واحدة)
analyze-diarization-model-missing = لم يُعثر على نموذج تمييز المتحدثين؛ يتابع العمل بمتحدث واحد
analyze-fewer-speakers = كان المتوقع { $expected } { $expected ->
    [one] متحدث
    [two] متحدثين
    [few] متحدثين
    [many] متحدثًا
   *[other] متحدث
}، ومُيِّز منهم { $found }: لم تُضف الأصوات الناقصة
analyze-speakers-matched = طوبقت الأصوات بين أجزاء التسجيل: { $speakers } { $speakers ->
    [one] متحدث
    [two] متحدثان
    [few] متحدثون
    [many] متحدثًا
   *[other] متحدث
}
analyze-transcript-cached = التفريغ النصي من الذاكرة المؤقتة: { $segments } { $segments ->
    [one] مقطع
    [two] مقطعان
    [few] مقاطع
    [many] مقطعًا
   *[other] مقطع
}
analyze-read-subs = تعذّرت قراءة الترجمة النصية { $path }: { $error }
analyze-subs-empty = الترجمة النصية غير معروفة الصيغة أو فارغة: { $path }
analyze-subs-imported = استُوردت الترجمة النصية: { $lines } { $lines ->
    [one] جملة
    [two] جملتان
    [few] جمل
    [many] جملة
   *[other] جملة
}، { $speakers } { $speakers ->
    [one] متحدث
    [two] متحدثان
    [few] متحدثون
    [many] متحدثًا
   *[other] متحدث
}
analyze-cloud-asr = التفريغ النصي في السحابة (OpenRouter STT)
analyze-cloud-stt-failed = التعرّف السحابي على الكلام: { $error }
analyze-cloud-done = السحابة: { $lines } { $lines ->
    [one] جملة
    [two] جملتان
    [few] جمل
    [many] جملة
   *[other] جملة
}، { $speakers } { $speakers ->
    [one] متحدث
    [two] متحدثان
    [few] متحدثون
    [many] متحدثًا
   *[other] متحدث
}
analyze-hallucination-filter = مرشّح هلوسة التعرّف على الكلام: { $error }
analyze-asr-piece = التعرّف على الكلام: القطعة { $n } من { $total }
analyze-asr-piece-overflow = القطعة { $n }: فقد CrisperWhisper خيط الكلام فيها (لا كلام أو موسيقى أو ضجيج)؛ يُعاد التعرّف عليها بأجزاء من 30 ثانية
analyze-asr-to-crisperwhisper = اللغة "{ $lang }": لا يعرفها Parakeet، فيجري التعرّف بـ CrisperWhisper
analyze-asr-no-words = في الفيديو { $speech } ث من الكلام، وعدد الكلمات التي سمعها Parakeet فيها { $words }: لا يعرف Parakeet سوى 25 لغة أوروبية. اختر اللغة المصدر في النافذة بدل «تلقائي» — فعند اختيار لغة من خارج أوروبا يحوّل الاستوديو التعرّف على الكلام إلى Whisper.
analyze-hidden-hallucinations = أُخفيت جمل هلوسة التعرّف على الكلام (بلا صوت): { $count }: { $lines }
analyze-hidden-by-text = أُخفيت العناوين والأصوات المُتعرَّف عليها خطأً بحسب نصها (يوجد صوت في الفترة، لكن الصوت البشري غير منفصل عن الموسيقى): { $count }: { $lines }
analyze-voiced-suspects = تبدو كهلوسة لكن فيها صوتًا، فتبقى بعلامة: { $count }: { $lines }
analyze-merged-fragments = دمج المقاطع: العدد { $before } -> { $after }
analyze-characters-by-voice = الشخصيات بحسب الصوت: { $count }
analyze-segments-speakers = { $segments } { $segments ->
    [one] مقطع
    [two] مقطعان
    [few] مقاطع
    [many] مقطعًا
   *[other] مقطع
}، { $speakers } { $speakers ->
    [one] متحدث
    [two] متحدثان
    [few] متحدثون
    [many] متحدثًا
   *[other] متحدث
}
analyze-project-unparsable = تعذّر تحليل project.json ({ $error }): يحوي الملف مسرد المشروع، لذا توقّف التحليل حفاظًا عليه
analyze-glossary-fixed = المسرد: صُحّح { $count } { $count ->
    [one] خطأ
    [two] خطآن
    [few] أخطاء
    [many] خطأً
   *[other] خطأ
} في التعرّف على المصطلحات
analyze-no-speech-nodub = لا توجد مقاطع كلام؛ يبقى المسار الأصلي (nodub)
analyze-auto-nodub = تلقائي: لا كلام يستحق الدبلجة -> NODUB (الأصل + ترجمة النص الظاهر على الشاشة)
analyze-casting-style = أوصاف الشخصيات من ملف توزيع الأصوات -> نمط الترجمة (عدد الأحرف: { $chars })
analyze-empty-removed = أُزيلت المقاطع التي لا كلمات فيها: { $count }
analyze-translation-cached = الترجمة من الذاكرة المؤقتة
analyze-ocr-cached = اكتشاف النص الظاهر على الشاشة من الذاكرة المؤقتة
analyze-audio-no-ocr = وضع الصوت: لا فيديو، فلا حاجة إلى اكتشاف النص الظاهر على الشاشة
analyze-ocr-off = اكتشاف النص المدمج في الصورة متوقف (مربع الاختيار)
analyze-content-type = نوع المحتوى (تلقائي): { $kind }
analyze-casting-cached = توزيع الأصوات من الذاكرة المؤقتة
analyze-casting-checkpoint = لم تُحفظ نقطة استئناف توزيع الأصوات: { $error }
analyze-profile-voices-missing = لم يُعثر على أصوات ملف التوزيع في voices/ -> استنساخ: { $voices }
analyze-profile-voices-applied = طُبّقت على الدبلجة أصوات ملف التوزيع المنقولة ({ $count } { $count ->
    [one] شخصية
    [two] شخصيتان
    [few] شخصيات
    [many] شخصية
   *[other] شخصية
})
analyze-audio-no-casting = وضع الصوت: لا فيديو، فلا حاجة إلى توزيع أصوات الشخصيات
analyze-cache-not-saved = تعذّر حفظ cache.json: { $error } (غير حرج)

## Casting, recording, voice library

casting-relabel = إعادة التسمية بحسب الصوت: { $count } { $count ->
    [one] شخصية
    [two] شخصيتان
    [few] شخصيات
    [many] شخصية
   *[other] شخصية
} بحسب الصوت (وجد تمييز المتحدثين { $found })
casting-skipped-no-speech = تُخطّي توزيع الأصوات: لا توجد مقاطع كلام
casting-skipped-no-speakers = تُخطّي توزيع الأصوات: لا يوجد متحدثون
casting-speakers-ranked = الشخصيات المتحدثة: { $count } (مرتبة بحسب مدة الكلام)
casting-faces-bound = الوجوه المربوطة بالمتحدثين: { $count } من { $total }
casting-bit-part-skipped = { $character }: للمتحدث { $speaker } جملة واحدة وليس له وجه ولا صوت -> تُخطّي (دور ثانوي لا يستحق التوزيع)
casting-character-face = { $character }: المتحدث { $speaker }، { $lines } { $lines ->
    [one] جملة
    [two] جملتان
    [few] جمل
    [many] جملة
   *[other] جملة
}، { $seconds } ث من الكلام، الوجه: نعم
casting-character-no-face = { $character }: المتحدث { $speaker }، { $lines } { $lines ->
    [one] جملة
    [two] جملتان
    [few] جمل
    [many] جملة
   *[other] جملة
}، { $seconds } ث من الكلام، الوجه: لا
casting-profile-other-type = ملف التوزيع من نوع آخر ({ $previous } ≠ { $current })؛ تُخطّيت المطابقة بين الحلقات
casting-cross-episode = عبر الحلقات: الأسماء والأصوات المنقولة: { $count }
casting-saved = casting.json جاهز: { $count } { $count ->
    [one] شخصية
    [two] شخصيتان
    [few] شخصيات
    [many] شخصية
   *[other] شخصية
}
casting-save-failed = تعذّرت كتابة casting.json: { $error }
casting-faces-collected = الوجوه المجموعة: { $faces } (العينات: { $samples })
casting-face-clusters = هويات الوجوه (مجموعات بحسب المتجه): { $count }
casting-anime-detector-missing = لم يُعثر على كاشف الأنمي ({ $path })؛ بلا صور رمزية
casting-anime-detector-failed = لم يُحمَّل كاشف الأنمي: { $error }؛ بلا صور رمزية
casting-scrfd-missing = لم يُعثر على SCRFD؛ بلا صور رمزية (توزيع بحسب الصوت)
casting-scrfd-failed = لم يُحمَّل SCRFD: { $error }؛ بلا صور رمزية
casting-embedder-missing = لم يُعثر على { $model } ({ $path })؛ صور رمزية بلا تضمين
casting-embedder-failed = لم يُحمَّل { $model }: { $error }؛ صور رمزية بلا تضمين
casting-no-frame = لم يستخرج ffmpeg الإطار
casting-voice-no-vocals = تُخطّي تضمين الصوت: لا يوجد صوت بشري نقي
casting-voice-no-model = تُخطّي الصوت: لا يوجد نموذج WeSpeaker ({ $path })
casting-voice-model-failed = لم يُحمَّل WeSpeaker: { $error }؛ تُخطّي الصوت
casting-voice-trim-failed = عينة صوت { $speaker }: فشل القص: { $error }
casting-voice-embedding-failed = صوت { $speaker }: فشل التضمين: { $error }
casting-voice-embeddings = تضمينات الأصوات: { $count }
casting-applying-profile = تطبيق ملف التوزيع من المكتبة: { $slug }
casting-library-profile-missing = لم يُعثر على ملف التوزيع «{ $slug }» في المكتبة؛ لم يُطبَّق شيء
record-busy = التسجيل قيد التنفيذ بالفعل
record-mic-not-found = لم يُعثر على الميكروفون «{ $name }»: فُصل أو غُيّر اسمه؛ اختر ميكروفونًا آخر
record-no-mic = لم يُعثر على ميكروفون
record-mic-config = إعدادات الميكروفون: { $error }
record-create-wav = تعذّر إنشاء ملف wav: { $error }
record-format-unsupported = الصيغة { $format } غير مدعومة
record-mic-open = تعذّر فتح الميكروفون: { $error }
record-mic-start = تعذّر تشغيل الميكروفون: { $error }
record-not-recording = لا يوجد تسجيل جارٍ
voices-not-file-list = { $page }: ليست قائمة ملفات: { $error }
voices-list-endless = { $page }: قائمة ملفات مجموعة البيانات لا تنتهي
voices-too-large = { $url }: أكبر من الحجم المعتمد ({ $size } بايت)
voices-size-mismatch = { $url }: الحجم المستلَم { $got } بايت والمعتمد { $size }
voices-fetch-failed = فشل التنزيل (عدد المحاولات: { $tries }): { $error }. تحقق من الشبكة واضغط مرة أخرى: يُستأنف التنزيل من حيث انقطع.
voices-sha-mismatch = { $url }: قيمة SHA-256 { $got } لا تطابق القيمة المعتمدة { $want }
voices-bad-name = اسم غير صالح
voices-not-in-dataset = الصوت { $name } ليس في مجموعة البيانات { $dataset }
voices-bad-size = { $name }: الحجم في الفهرس غير صالح
voices-no-sha = { $name }: لا توجد قيمة SHA-256 في الفهرس
voices-pack-downloading = تنزيل حزمة الأصوات
voices-pack-folder = تُحفظ حزمة الأصوات في مجلد الأصوات في البرنامج، والأصوات الآن في { $path } (DUBENGINE_VOICES)
voices-pack-taken = أُخذت من { $app }: { $count } { $count ->
    [one] ملف
    [two] ملفان
    [few] ملفات
    [many] ملفًا
   *[other] ملف
}
voices-pack-done = تم: { $count } { $count ->
    [one] ملف
    [two] ملفان
    [few] ملفات
    [many] ملفًا
   *[other] ملف
}

## Downloads by link

url-no-fetch = لا يوجد تنزيل { $id }
url-stopped = متوقف
url-already-downloading = هذا الرابط قيد التنزيل بالفعل: { $id }
url-probe-not-json = ردّ yt-dlp -J ليس JSON: { $error }؛ { $stderr }
url-interrupted = توقّف التنزيل عند إغلاق الاستوديو؛ ما نُزّل موجود في مجلده ويُستأنف منه
url-not-a-link = «{ $url }» ليس رابطًا: { $error }
url-not-http = «{ $url }» ليس رابط http(s)
url-bad-subs-lang = «{ $lang }» ليس رمز لغة للترجمة النصية
url-cookies-not-file = { $path } ليس ملف cookies.txt بحجم أقصاه 1 ميغابايت
url-cookies-empty-or-large = ملف cookies.txt فارغ أو أكبر من 1 ميغابايت
url-thread-failed = لم يبدأ مسار التنزيل: { $error }
url-cookies-gone = اختفى ملف cookies.txt الخاص بهذا التنزيل من مجلده؛ ابدأ التنزيل من جديد مع ملف cookies.txt
url-disk-space = يلزم نحو { $need } ميغابايت، والمتاح { $free } ميغابايت
url-no-subs = ليس للفيديو ترجمة نصية «{ $lang }» من إعداد بشر (المتاح: { $have })
url-no-subs-none = ليس للفيديو ترجمة نصية «{ $lang }» من إعداد بشر (ولا توجد ترجمات أصلًا)
url-no-media-file = انتهى yt-dlp، لكن لا يوجد ملف فيديو في { $path }: { $stderr }
url-subs-failed = لم تُنزَّل الترجمة النصية «{ $lang }» ({ $code }): { $error }
url-ytdlp-start = تعذّر تشغيل yt-dlp: { $error }
url-ytdlp-wait = تعذّر انتظار yt-dlp: { $error }
url-still-downloading = { $id } لا يزال قيد التنزيل
url-cancelled-removed = أُلغي { $id } وحُذف ما نُزّل منه: ابدأ تنزيلًا جديدًا
url-still-stopping = { $id } لا يزال يتوقف؛ حاول مرة أخرى بعد ثوانٍ
url-cancel-first = { $id } لا يزال قيد التنزيل؛ ألغِه أولًا
url-no-subs-file = انتهى yt-dlp دون ملف ترجمة نصية في { $path }: { $stderr }
url-no-parent = ليس للمسار { $path } مجلد أب
url-subs-empty = لا توجد أي جمل في الترجمة النصية { $path }
url-ytdlp-missing = مكوّن ytdlp غير منزَّل
url-bad-quality = الجودة «{ $quality }»: best أو 1080 أو 720 أو 480 أو audio

## yt-dlp

ytdlp-update-missing = تحديث yt-dlp { $version } ({ $path }) غير موجود؛ تعمل النسخة المعتمدة { $pinned }
ytdlp-http-client = عميل HTTP: { $error }
ytdlp-tag-not-version = إصدار yt-dlp الموسوم «{ $tag }» ليس رقم نسخة
ytdlp-no-checksum = لا يحتوي { $url } على { $file }
ytdlp-new-says = يسمّي yt-dlp الجديد { $tag } نفسه «{ $said }»؛ تبقى { $current }
ytdlp-new-failed = لم يبدأ yt-dlp الجديد { $tag }: { $error }؛ تبقى { $current }
ytdlp-too-large = { $url }: أكبر من { $limit } بايت
ytdlp-sha-mismatch = { $url }: قيمة SHA-256 { $got } لا تطابق SHA2-256SUMS { $want }
ytdlp-exit-code = رمز الخروج { $code }: { $stderr }
ytdlp-component-missing = مكوّن ytdlp (yt-dlp وdeno) غير منزَّل
ytdlp-no-ffmpeg = لا يوجد ffmpeg: لا مكوّن ffmpeg ولا ffmpeg.exe في PATH
ytdlp-start = تعذّر تشغيل { $program }: { $error }
ytdlp-timeout = لم يردّ yt-dlp خلال { $seconds } ث: { $stderr }
ytdlp-playlist = الرابط قائمة تشغيل أو قناة ({ $count } { $count ->
    [one] فيديو
    [two] فيديوهان
    [few] فيديوهات
    [many] فيديو
   *[other] فيديو
})، وليس فيديو واحدًا
ytdlp-redirect-only = ليس في الرابط فيديو بحد ذاته، بل رابط يحيل إلى غيره
ytdlp-live = بث مباشر ({ $status })
ytdlp-thumbnail-not-image = الصورة المصغرة ليست صورة ({ $mime })
ytdlp-thumbnail-too-large = الصورة المصغرة أكبر من 4 ميغابايت
ytdlp-failed-silently = فشل yt-dlp دون رسالة

## Render: voicing, QC, mix, mux

render-input = المُدخل { $width }x{ $height } المدة={ $duration } ث
render-nodub-original = nodub: مسار الصوت الأصلي
render-done-audio = تم (الصوت فقط) -> { $path }
render-building-ass = بناء ملف ASS (العناوين + الترجمة النصية المدبلجة)
render-burning = دمج الترجمة النصية والتمويه في الصورة (ffmpeg + libass، NVENC)
render-burn-off = الترجمة النصية والعناوين متوقفة (subs.burn=off)
render-encode-cpu-mode = يعمل الاستوديو على المعالج، لذا يُرمَّز الفيديو على المعالج (x264)، وهذا أبطأ من بطاقة الرسوميات
render-encode-cpu-driver = إصدار تعريف NVIDIA { $have } أقدم من { $need } الذي يلزمه الترميز على بطاقة الرسوميات، لذا يُرمَّز الفيديو على المعالج (x264)، وهذا أبطأ. حدّث التعريف من موقع NVIDIA ليجري الترميز على البطاقة
render-muxing = دمج الفيديو والصوت في ملف واحد
render-track-dub = { $lang } (دبلجة)
render-track-original = { $lang } (الأصل)
render-two-tracks = مساران: { $dub } + { $original } -> { $container }
render-multitrack-failed = فشل دمج المسارات المتعددة ({ $error }) -> مسار واحد
render-subtitle-tracks = الترجمة النصية كمسارات mkv: { $tracks }
render-subtitle-tracks-failed = الترجمة النصية كمسارات mkv: { $error }
render-mp4-companion-failed = لم يُبنَ ملف mp4 المرافق ({ $error })؛ يفتح المشغّل ملف mkv (يعمل VLC)
render-done = تم -> { $path }
render-dub-audio-done = صوت الدبلجة جاهز
render-synth-thread-ended = انتهى مسار توليد الصوت دون نتيجة
render-synth-timeout = انتهت مهلة توليد الصوت بعد أكثر من { $seconds } ث؛ أُلغي والمحرك متاح
render-engine-stuck = لم يُلغَ توليد الصوت بعد أكثر من { $seconds } ث؛ أُوقف إنتاج الفيديو (توقف المحرك عن الاستجابة داخل مكتبة DLL)
render-higgs-load-failed = تعذّر تحميل مكتبة Higgs DLL: { $error }
render-higgs-gpu-old = لا يمكن تشغيل صوت Higgs المحلي على { $card }: تلزمه بطاقة NVIDIA من معمارية Maxwell فما بعد (قدرة الحوسبة { $min }، أي GTX 900 أو أحدث). اختر صوت «Google · مباشر» أو «OpenRouter».
render-higgs-driver-old = يحتاج صوت Higgs المحلي إلى تعريف NVIDIA بالإصدار { $min } أو أحدث، وتعريفك أقدم: { $card }. حدّث التعريف أو اختر صوت «Google · مباشر» أو «OpenRouter».
render-higgs-engine-failed = لم ينطق Higgs أي جملة: فشل المحرك قبل صدور أي صوت ({ $error })
render-higgs-no-gpu = يحتاج صوت Higgs المحلي إلى بطاقة NVIDIA تدعم CUDA، ولم يُعثر على أي بطاقة ({ $card }). اختر صوت «Google · مباشر» أو «OpenRouter».
render-defect-runaway = تسجيل مفرط في الطول
render-defect-cutoff = انقطاع في الكلام
render-defect-silence = صمت
render-defect-hum = طنين
render-defect-repeat = مقطع مكرر
render-defect-end-burst = فرقعة أو كلمة زائدة في النهاية
render-defect-padding = معظمه صمت
render-defect-whistle = صفير
render-defect-hiss = فحيح في الوقفات
render-defect-clipping = تشويه بالقص
render-cloud-defect = ⚠ المقطع { $line }: عيب في الصوت السحابي المولَّد ({ $defect })؛ أعد توليد الجملة في المحرر
render-voice-gender = ⚠ صوت المتحدث { $speaker } { $want }، لكن صوت الدبلجة { $got }؛ اختر صوتًا آخر
render-gender-male = ذكوري
render-gender-female = أنثوي
render-recognition-no-answer = لم يُعد التعرّف على الكلام أي ردّ
render-second-pass-overflow = طلبت التمريرة الثانية لتوليد الصوت اختصار النص، والاختصار متوقف فيها
render-no-translated-lines = لا توجد جمل مترجمة -> صمت، المسار الأصلي
render-takes-of-removed-lines = مُسحت سجلات التسجيلات للجمل المحذوفة: { $count }
render-extracting-audio = استخراج الصوت (ffmpeg، 44.1 كيلوهرتز ستيريو)
render-separator-missing = لم يُعثر على محرك الفصل -> بلا خلفية (keep_music متوقف)
render-ref-from-mix = مرجع الاستنساخ مأخوذ من المزج غير المفصول: تُسمع فيه الخلفية الأصلية أيضًا
render-emotion-ref-failed = المقطع { $segment }: لم يُقص مرجع الانفعال ({ $error })؛ يُستخدم مرجع هوية المتحدث
render-cloud-voices = الأصوات السحابية بحسب المتحدث: { $voices }
render-synth-keys-reset = { $error }؛ تبدأ مفاتيح توليد الصوت من جديد
render-synthesizing = توليد { $count } من { $total } { $total ->
    [one] مقطع
    [two] مقطعين
    [few] مقاطع
    [many] مقطعًا
   *[other] مقطع
}
render-voicing-cached = الصوت المولَّد من الذاكرة المؤقتة: { $count } { $count ->
    [one] مقطع
    [two] مقطعان
    [few] مقاطع
    [many] مقطعًا
   *[other] مقطع
}
render-cloud-tts-parallel = توليد الصوت السحابي: { $count } { $count ->
    [one] مقطع
    [two] مقطعان
    [few] مقاطع
    [many] مقطعًا
   *[other] مقطع
} (المسارات المتوازية: { $threads })
render-cloud-tts-ready = توليد الصوت السحابي: اكتمل التوليد المسبق ({ $count } { $count ->
    [one] مقطع
    [two] مقطعان
    [few] مقاطع
    [many] مقطعًا
   *[other] مقطع
})
render-takes-quarantined = { $error }؛ عُزل سجل تسجيلات الجملة { $line } في { $path } وبدأ من جديد
render-pinned-take = الجملة { $line }: يُشغَّل التسجيل المثبّت؛ لا يحلّ توليد الصوت الجديد محلّه
render-take-unpinned = الجملة { $line }: أُلغي تثبيت التسجيل لأن نص الجملة تغيّر
render-selected-take = الجملة { $line }: يُشغَّل التسجيل المختار { $take }؛ لا يحلّ توليد الصوت الجديد محلّه
render-write-cloud-segment = تعذّرت كتابة المقطع السحابي seg{ $line }: { $error }
render-cloud-tts-failed = ⚠ المقطع { $line }: فشل توليد الصوت السحابي ({ $error })؛ يبقى الأصل
render-loading-higgs = تحميل Higgs
render-failures-kept-generated = ⚠ المقطع { $line }: مرات فشل توليد الصوت: { $attempts } ({ $error })؛ يُستخدم التسجيل المولَّد (المدى { $range } ديسيبل)
render-failures-kept-original = ⚠ المقطع { $line }: مرات فشل توليد الصوت أو انتهاء مهلته: { $attempts } ({ $error })؛ تبقى الجملة الأصلية
render-regenerating = المقطع { $line }: { $error }؛ إعادة التوليد ({ $attempt }/{ $attempts })
render-defects-kept-generated = ⚠ المقطع { $line }: في كل المحاولات ({ $attempts }) عيب ({ $defect })؛ يُستخدم التسجيل المولَّد (المدى { $range } ديسيبل)
render-silent-kept-original = ⚠ المقطع { $line }: عدد المحاولات التي بلا صوت: { $attempts }؛ يُستخدم الأصل
render-retry-alt-ref = مرجع آخر
render-retry-temperature = درجة حرارة أعلى
render-defect-regenerating = المقطع { $line }: عيب في الصوت المولَّد ({ $defect })؛ إعادة التوليد ({ $via } { $attempt }/{ $attempts })
render-write-segment = تعذّرت كتابة seg{ $line }: { $error }
render-too-many-artifacts = توليد الصوت: يستمر محرك الصوت في الفشل (الجمل الفاشلة على التوالي: { $in_a_row }، ومجموع مرات الفشل: { $retries })؛ لا تجدي إعادة المحاولة. الأسباب: { $causes }؛ آخر خطأ: { $last }. توقّف عند المقطع { $line }.
render-cause-engine = خطأ في المحرك
render-multi-take = المقطع { $line }: تسجيلات متعددة؛ اختير التسجيل الأقرب إلى المدة المتاحة (بفارق { $deviation } ث)
render-stretch-over-cap = المقطع { $line }: يلزمه تسريع x{ $needed } (المدة المتاحة { $slot } ث) والحد الأقصى x{ $cap }؛ النص أسرع من المعتاد
render-lead-into-silence = البدء في الصمت: { $lines ->
    [one] تبدأ جملة واحدة
    [two] تبدأ جملتان
    [few] تبدأ { $lines } جمل
    [many] تبدأ { $lines } جملة
   *[other] تبدأ { $lines } جملة
} أبكر، بمجموع { $seconds } ث، بدل تسريعها
render-silence-trimmed = قص الصمت من الصوت المولَّد: قُصّت { $seconds } ث من { $lines } { $lines ->
    [one] جملة
    [two] جملتين
    [few] جمل
    [many] جملة
   *[other] جملة
} ({ $pauses } ث منها وقفات)؛ صار التسريع بعد القص ضمن الحد الأقصى في { $into_cap } { $into_cap ->
    [one] جملة
    [two] جملتين
    [few] جمل
    [many] جملة
   *[other] جملة
}
render-fit-summary = الملاءمة: المقاطع فوق الحد الأقصى { $over }/{ $total } ({ $share }%)
render-fit-summary-drift = الملاءمة: المقاطع فوق الحد الأقصى { $over }/{ $total } ({ $share }%)، ومرات استدراك التزامن: { $drift }
render-qc-start = فحص الجودة: فحص { $count } { $count ->
    [one] جملة
    [two] جملتين
    [few] جمل
    [many] جملة
   *[other] جملة
} بالتفريغ النصي
render-qc-unheard = فحص الجودة: الجمل التي لم تُفحص: { $count } من { $total }؛ فشل التعرّف على الكلام: { $reason }
render-qc-mismatch = فحص الجودة: { $count ->
    [one] جملة واحدة لا تطابق
    [two] جملتان لا تطابقان
    [few] { $count } جمل لا تطابق
    [many] { $count } جملة لا تطابق
   *[other] { $count } جملة لا تطابق
} الترجمة؛ إعادة توليد الصوت
render-qc-resynthesized = فحص الجودة: أُعيد توليد صوت المقطع { $line } (المحاولة { $attempt })
render-qc-unconfirmed = ⚠ فحص الجودة: تعذّر تأكيد المقطع { $line } («{ $text }»)؛ راجع الجملة يدويًا
render-qc-kept-mismatch = ⚠ فحص الجودة: المقطع { $line } لا يطابق النص المترجم؛ يبقى التسجيل المولَّد
render-qc-resynth-unheard = فحص الجودة: { $count ->
    [one] لم تُفحص جملة واحدة أُعيد توليدها
    [two] لم تُفحص جملتان أُعيد توليدهما
    [few] لم تُفحص { $count } جمل أُعيد توليدها
    [many] لم تُفحص { $count } جملة أُعيد توليدها
   *[other] لم تُفحص { $count } جملة أُعيد توليدها
}؛ فشل التعرّف على الكلام: { $reason }
render-qc-summary = نتيجة فحص الجودة: صُحّح { $fixed }/{ $total }، والباقي موسومًا: { $flagged }، وما لم يُفحص: { $unheard }
render-qc-all-confirmed = فحص الجودة: كل جملة مؤكدة بالتفريغ النصي ✓
render-qc-rest-confirmed = فحص الجودة: بقية الجمل مؤكدة بالتفريغ النصي
render-laying-out = وضع الدبلجة على الخط الزمني
render-peak-limiter = محدّد الذروة: { $lines } { $lines ->
    [one] جملة
    [two] جملتان
    [few] جمل
    [many] جملة
   *[other] جملة
}، العينات المتجاوزة للسقف { $ceiling } التي خُفضت دون تشويه بالقص: { $samples }
render-tempo-fit = ملاءمة إيقاع المسار كله x{ $factor }
render-voiceover-envelope = تعليق صوتي: الأصل بمستوى { $db } ديسيبل تحت الترجمة، وكاملًا في الوقفات (غلاف ديناميكي، عدد الكتل: { $blocks })
render-voiceover-flat = تعليق صوتي: الغلاف غير متاح -> خفض ثابت
render-mix-no-ducking = المزج: الموسيقى + صوت الدبلجة (خفض صوت الأصل متوقف، خلفية كاملة)
render-mix-ducking = المزج: الموسيقى + صوت الدبلجة (خفض صوت الأصل مفعّل، غلاف، عدد الكتل: { $blocks })
render-mix-sidechain = الغلاف غير متاح -> خفض صوت الأصل بالسلسلة الجانبية
render-mix-plain = السلسلة الجانبية غير متاحة -> مزج بسيط
render-loudness-off = توحيد مستوى الصوت متوقف: يبقى المزج كما هو
render-loudness-normalizing = توحيد مستوى الصوت (EBU R128، الذروة الحقيقية)
render-loudnorm-skipped = تُخطّي loudnorm ({ $error })
render-track-gain = كسب المسار { $db } ديسيبل
render-dub-timings-not-written = لم تُكتب توقيتات الدبلجة للترجمة النصية: لم يطابق التخطيط (الجمل: { $lines }، النطاقات: { $spans }) المقاطع ({ $segments })؛ تتبع الترجمة النصية التوقيتات الأصلية
render-dub-timing-mismatch = توقيتات الدبلجة: الجملة { $line } في عرض توليد الصوت لا تطابق مقطع المشروع رقم { $index }
render-word-timings = توقيتات كلمات الترجمة النصية: التعرّف على { $count } { $count ->
    [one] جملة مدبلجة
    [two] جملتين مدبلجتين
    [few] جمل مدبلجة
    [many] جملة مدبلجة
   *[other] جملة مدبلجة
}
render-refs-unchecked = فحص المراجع: { $count ->
    [one] قُبل مرشح واحد
    [two] قُبل مرشحان
    [few] قُبلت { $count } مرشحات
    [many] قُبل { $count } مرشحًا
   *[other] قُبل { $count } مرشح
} دون فحص؛ فشل التعرّف على الكلام: { $error }
render-refs-all-failed = ⚠ المتحدث { $speaker }: لم يجتز أي مرشح للمرجع الفحص (المسموع: «{ $heard }»)؛ يؤخذ الأفضل بحسب الدرجة
render-speaker-ref-failed = مرجع المتحدث { $speaker }: { $error }
render-speaker-ref = مرجع المتحدث { $speaker }: «{ $text }» ({ $seconds } ث، { $candidates } { $candidates ->
    [one] مرشح
    [two] مرشحان
    [few] مرشحين
    [many] مرشحًا
   *[other] مرشح
}، الفحص سليم)
render-speaker-ref-unchecked = مرجع المتحدث { $speaker }: «{ $text }» ({ $seconds } ث، { $candidates } { $candidates ->
    [one] مرشح
    [two] مرشحان
    [few] مرشحين
    [many] مرشحًا
   *[other] مرشح
}، الفحص ⚠ فاشل)

## Setup: components

setup-comp-higgs-purpose = ينطق الترجمة بأصوات الممثلين الأصليين
setup-comp-higgs-engine-name = محرك audio.cpp
setup-comp-higgs-engine-purpose = البرنامج الذي يشغّل صوت Higgs والتعرّف على الكلام بـ CrisperWhisper
setup-comp-gemma-purpose = يترجم الكلام ويقرأ النص الظاهر في الإطار
setup-comp-gemma-q5-0-purpose = الترجمة والنص الظاهر على الشاشة — أدق من q4_0
setup-comp-gemma-q6-k-purpose = الترجمة والنص الظاهر على الشاشة — أدق أيضًا
setup-comp-gemma-q8-0-purpose = الترجمة والنص الظاهر على الشاشة — الأدق والأثقل
setup-comp-parakeet-purpose = يتعرّف على الكلام في الفيديو مع توقيت كل كلمة
setup-comp-transcribe-engine-purpose = محرك التعرّف على الكلام transcribe.cpp على GPU؛ يعمل عليه Parakeet
setup-comp-transcribe-engine-cpu-purpose = محرك التعرّف على الكلام transcribe.cpp على المعالج، لجهاز بلا NVIDIA؛ يعمل عليه Parakeet بسرعة أقل
setup-comp-transcribe-engine-cuda12-purpose = محرك التعرّف على الكلام transcribe.cpp لبطاقة أو تعريف NVIDIA أقدم (CUDA 12.9)؛ يعمل عليه Parakeet
setup-comp-transcribe-engine-vulkan-purpose = محرك التعرّف على الكلام transcribe.cpp عبر Vulkan، لبطاقة AMD أو Intel أو عند ضبط التعرّف على Vulkan: Parakeet Ultra وتحديد اللغة
setup-comp-higgs-q6-k-purpose = الأصوات — نسخة أخف من Q8_0
setup-comp-higgs-q4-k-m-purpose = الأصوات — أخف نسخة
setup-comp-parakeet-ultra-purpose = التعرّف على الكلام — نسخة مدرَّبة تدريبًا إضافيًا بأخطاء أقل
setup-comp-crisperwhisper-purpose = التعرّف على الكلام في 99 لغة مع الطوابع الزمنية، لا في اللغات الأوروبية الـ 25 وحدها كما في Parakeet. الترخيص: nyra health Non-Commercial (LICENSE.md بجانب الأوزان)
setup-comp-langid-purpose = يتعرّف على لغة التسجيل عندما تُترك اللغة المصدر على «تلقائي»، لصالح CrisperWhisper
setup-comp-dpdfnet-name = إزالة الضجيج DPDFNet
setup-comp-dpdfnet-purpose = يزيل الضجيج من مراجع الأصوات والتسجيلات، مع ضبط للشدة كي لا يبدو الكلام مصطنعًا (10.5 ميغابايت)
denoise-missing = نموذج إزالة الضجيج DPDFNet غير منزَّل: نزّله من الإعدادات ← النماذج.
voice-denoising = إزالة الضجيج من { $name }…
setup-comp-silero-vad-name = Silero VAD v6.2
setup-comp-silero-vad-purpose = يحدد مواضع الكلام في التسجيل، فيُقطَّع الطويل منه عند الوقفات للتعرّف على الكلام لا في منتصف كلمة (1.2 ميغابايت)
setup-comp-sortformer-name = من يتحدث (حتى 8 أصوات)
setup-comp-sortformer-purpose = يقسّم الجمل بحسب المتحدث، ليأخذ كل واحد صوته الخاص
setup-comp-roformer-purpose = يفصل الصوت البشري عن الموسيقى والضجيج، لتبقى الخلفية
setup-comp-roformer-q5-purpose = فصل الصوت البشري — نسخة أخف من Q8_0
setup-comp-roformer-q4-purpose = فصل الصوت البشري — أخف نسخة
setup-comp-casting-name = توزيع أصوات الشخصيات (الوجوه والأصوات)
setup-comp-casting-purpose = يتعرّف على الشخصيات بالوجه والصوت، ليحتفظ كل منها بصوته نفسه
setup-comp-bsroformer-engine-name = محرك فصل الصوت البشري (NVIDIA)
setup-comp-bsroformer-engine-purpose = البرنامج الذي يفصل الصوت البشري على بطاقة الرسوميات
setup-comp-bsroformer-engine-cpu-name = محرك فصل الصوت البشري (المعالج)
setup-comp-bsroformer-engine-cpu-purpose = لجهاز بلا NVIDIA: يعمل على المعالج بسرعة أقل
setup-comp-llama-name = خادم الترجمة (llama.cpp)
setup-comp-llama-purpose = البرنامج الذي يشغّل Gemma للترجمة والنص الظاهر على الشاشة
setup-llama-vulkan-glibc = يعمل Gemma على البطاقة عبر Vulkan: نسخة CUDA من llama.cpp تحتاج glibc { $need } أو أحدث، والنظام لديك { $glibc }
setup-comp-onnxruntime-purpose = لازم للتعرّف على الكلام والنص الظاهر على الشاشة والمتحدثين
setup-comp-onnxruntime-gpu-purpose = ليجري التعرّف على الكلام والمتحدثين على بطاقة الرسوميات لا على المعالج
setup-comp-ffmpeg-purpose = يقرأ الفيديو والصوت ويجمّعهما
setup-comp-ytdlp-name = التنزيل بالرابط (yt-dlp + deno)
setup-comp-ytdlp-purpose = تنزيل فيديو بالرابط (YouTube ومواقع yt-dlp الأخرى) إلى مشروع جديد
setup-comp-cuda-runtime-purpose = مكتبات NVIDIA التي تستخدمها المحركات على بطاقة الرسوميات؛ لا حاجة إلى تثبيت CUDA منفصل
setup-comp-cudnn-purpose = لازم للتعرّف على الكلام والمتحدثين على بطاقة الرسوميات
setup-comp-vcruntime-purpose = مكتبات نظام Windows للمحركات (مضمّنة)
setup-comp-ocr-name = النص الظاهر على الشاشة (OCR)
setup-comp-ocr-purpose = يجد النص المدمج في الفيديو ليغطّيه بالترجمة (مضمّن)
setup-comp-nvidia-driver-name = تعريف NVIDIA
setup-comp-nvidia-driver-purpose = لازم للعمل على بطاقة الرسوميات؛ يُثبَّت من موقع NVIDIA لا من التطبيق

## Setup: downloads and installation

setup-http-status = { $url }: الحالة { $status }
setup-write = كتابة: { $error }
setup-not-zip = ليس ملف zip: { $error }
setup-zip-entry = عنصر zip: { $error }
setup-open = تعذّر فتح { $path }: { $error }
setup-verifying = التحقق من SHA-256 للملف { $file }…
setup-install-record = سجل التثبيت: { $error }
setup-disk-space = المساحة غير كافية: يلزم { $need } غيغابايت والمتاح { $free } غيغابايت ({ $path })
setup-unknown-component = لا يوجد مكوّن { $id }
setup-not-removable = { $id } ليس مما يثبّته التطبيق
setup-component-busy = المكوّن قيد التنزيل الآن؛ أوقف التنزيل مؤقتًا
setup-paused = التنزيل متوقف مؤقتًا
setup-rate-limited = { $url }: يردّ الخادم بالحالة { $status } منذ { $minutes } دقيقة
setup-proxy-scheme = البروكسي { $proxy }: البروتوكول { $scheme } لا يناسب التنزيل (http وhttps وsocks4 وsocks5)
setup-proxy-no-host = البروكسي { $proxy }: لا يوجد مضيف
setup-proxy-no-port = البروكسي { $proxy }: لا يوجد منفذ
setup-proxy-credentials = البروكسي { $proxy }: لا يستطيع تنزيل النماذج (ureq) تمرير اسم مستخدم أو كلمة مرور كهذه إلى البروكسي: فيها / ? # أو مسافة أو حرف غير ASCII أو (في SOCKS5) نقطتان رأسيتان في كلمة المرور؛ تعمل الطلبات السحابية عبر هذا البروكسي، أما التنزيل فيحتاج كلمة مرور بلا هذه الرموز
setup-start-failed = { $url }: تعذّر البدء في { $retries } محاولات: { $error }
setup-chunk-manifest = بيان الأجزاء: { $error }
setup-range-incomplete = نطاق غير مكتمل: { $got }/{ $want } بايت
setup-range-failed = النطاق { $start }-{ $end } بعد { $retries } محاولات: { $error }
setup-range-status = النطاق { $start }-{ $end }: الحالة { $status } (المتوقع 206)
setup-range-read = تعذّرت قراءة النطاق: { $error }
setup-create = تعذّر إنشاء { $path }: { $error }
setup-read = قراءة: { $error }
setup-download-failed = { $url } بعد { $retries } محاولات: { $error }
setup-size-mismatch = { $file }: نُزّل { $got } بايت والحجم المحدد مسبقًا { $want }؛ يُحذف الملف وتبدأ المحاولة التالية من جديد
setup-hash-mismatch = { $file }: قيمة SHA-256 { $got } لا تطابق القيمة المحددة مسبقًا { $want }؛ يُحذف الملف وتبدأ المحاولة التالية من جديد
setup-unpacking = فك ضغط { $file }…
setup-rename = تعذّرت إعادة تسمية { $path }: { $error }
setup-waiting-other = انتظار تنزيل آخر للمكوّنات نفسها…
setup-delete = تعذّر حذف { $path }: { $error }
setup-downloading = تنزيل النماذج…
setup-source-changed = { $url }: يعطي الخادم { $got } بايت والحجم المحدد مسبقًا { $want }؛ تغيّر المصدر
setup-manifest-write = البيان { $path }: { $error }
setup-archive-no-files = لا يحتوي الأرشيف { $path } على أي من الملفات المطلوبة
setup-wheel-not-zip = حزمة wheel ليست ملف zip: { $error }
setup-wheel-entry = عنصر wheel: { $error }
setup-archive-no-dll = لا يحتوي الأرشيف { $path } على مكتبات
setup-unpack = فك ضغط { $path }: { $error }
setup-finalize = إنهاء { $path }: { $error }

## Settings applied after analysis

post-analyze-bad-vo-gain = vo_gain: المتوقع عدد بالديسيبل، لكن وصل { $value }
post-analyze-bad-flag = { $name }: المتوقع 0 أو 1، لكن وصل { $value }
post-analyze-bad-container = container: المتوقع mp4 أو mkv، لكن وصل { $value }
post-analyze-bad-voice-slots = voice_slots: المتوقع كائن {"{"}male:[…], female:[…]{"}"}
post-analyze-edit-failed = الإعداد بعد التحليل { $edit }: { $error }

## Messages of the engines and libraries: glossary, LLM, ASR, translation, separation, faces, TTS, captions, OCR

glossary-over-limit = عدد مدخلات المسرد { $total }، أكثر من الحد الأقصى { $max }
glossary-empty-term = المدخل { $entry } بلا مصطلح
glossary-field-too-long = المدخل { $entry } («{ $term }»): أحد الحقول يتجاوز الحد الأقصى لعدد الأحرف ({ $max })
glossary-duplicate = المصطلح «{ $term }» مكرر (المدخلان { $first } و{ $second })
glossary-tsv-keep = السطر { $line }: قيمة keep هي «{ $value }»، والمتوقع 1 أو 0
glossary-tsv-empty-term = السطر { $line } بلا مصطلح
glossary-one-of = أرسل المدخلات أو TSV، لا الاثنين معًا
glossary-nothing = لا شيء للحفظ: لا مدخلات ولا TSV
llm-spawn-failed = لم يبدأ llama-server: { $error }
llm-gguf-missing = لم يُعثر على نموذج GGUF ({ $path })
llm-log-file = سجل llama-server { $path }: { $error }
llm-exited-early = أنهى llama-server عمله قبل أن يصبح جاهزًا ({ $status })؛ stderr: { $stderr }
llm-not-ready = لم يعمل llama-server خلال { $secs } ث (المنفذ { $port })؛ stderr: { $stderr }
llm-no-gpu-device = يحتاج Gemma المحلي إلى بطاقة رسومات، ولا ترى نسخة llama.cpp أي بطاقة ({ $detail }). اختر OpenRouter أو خادمك الخاص للترجمة والرؤية، أو تحقق من تعريف بطاقة الرسوميات.
llm-http = فشل الطلب إلى النموذج: { $error }
llm-api = واجهة النموذج البرمجية: { $error }
llm-unreachable = لا اتصال بـ { $host }: تحقق من اتصال الإنترنت، أو اضبط البروكسي في الإعدادات ← البروكسي ({ $error })
llm-rejected = رفضت واجهة النموذج البرمجية الطلب ({ $status }): { $body }
llm-empty-answer = أعاد النموذج { $model } ردًّا فارغًا (دون ذكر السبب)
llm-empty-answer-reason = أعاد النموذج { $model } ردًّا فارغًا (finish_reason={ $reason })
llm-cut-short = بلغ النموذج { $model } حد { $max_tokens } { $max_tokens ->
    [one] رمز
    [two] رمزين
    [few] رموز
    [many] رمزًا
   *[other] رمز
} (finish_reason=length): الردّ ناقص؛ على الأرجح ينفق الحصة في التفكير — اختر نموذجًا بلا تفكير إلزامي
llm-prompt-cut = قرأ الخادم { $read } { $read ->
    [one] رمزًا
    [two] رمزين
    [few] رموز
    [many] رمزًا
   *[other] رمز
} فقط من طلب طوله { $chars } { $chars ->
    [one] حرف
    [two] حرفان
    [few] أحرف
    [many] حرفًا
   *[other] حرف
} وأسقط بدايته — سياقه أصغر من اللازم: ارفع num_ctx في Ollama أو طول السياق (Context Length) للنموذج في LM Studio
asr-engine = التعرّف على الكلام: { $error }
asr-wav-read = تعذّرت قراءة ملف wav { $path }: { $error }
asr-resample = إعادة أخذ العينات: { $error }
asr-speaker-count = يجب أن يكون عدد المتحدثين من 1 إلى { $max }
speakers-embedding = صوت المتحدث { $speaker }: { $error }
speakers-no-sample = المتحدث { $speaker }: لا توجد قطعة كلام مدتها 0.3 ثانية على الأقل لمطابقة الصوت
speakers-too-many-voices = أُعطي { $given } { $given ->
    [one] متحدث
    [two] متحدثان
    [few] متحدثين
    [many] متحدثًا
   *[other] متحدث
}، لكن في القطعة { $found } { $found ->
    [one] صوت مختلف
    [two] صوتان مختلفان
    [few] أصوات مختلفة
    [many] صوتًا مختلفًا
   *[other] صوت مختلف
}: تعذّر دمجها بأمان بحسب الصوت
speakers-bad-embedding = أعاد نموذج الصوت خصائص صوت فارغة أو غير صالحة
speakers-dimension-changed = تغيّر حجم خصائص الصوت
speakers-more-voices = في القطعة أصوات أكثر من عدد المتحدثين المعطى
speakers-unmatched = تعذّرت مطابقة أصوات القطعة بموثوقية مع العدد المعطى من المتحدثين
translate-format-json = الترجمة: يردّ النموذج بكائن JSON وفق المخطط ({ $model })
translate-format-json-probe = الترجمة: تجربة الردود بمخطط JSON ({ $model })؛ وإن رُفضت فبأسطر مرقّمة
translate-format-numbered = الترجمة: أسطر مرقّمة؛ لا يعلن النموذج { $model } دعم structured_outputs في فهرس OpenRouter
translate-schema-ignored = الترجمة: قبل { $model } مخطط JSON لكنه ردّ بأسطر مرقّمة؛ أسطر مرقّمة من الآن فصاعدًا
translate-schema-ignored-server = الترجمة: قبل الخادم مخطط JSON لكنه ردّ بأسطر مرقّمة؛ أسطر مرقّمة من الآن فصاعدًا
translate-schema-refused = الترجمة: رفض { $model } الردود بمخطط JSON ({ $status }: { $body })؛ أسطر مرقّمة من الآن فصاعدًا
translate-schema-refused-server = الترجمة: رفض الخادم الردود بمخطط JSON ({ $status }: { $body })؛ أسطر مرقّمة من الآن فصاعدًا
translate-line-flawed = الترجمة: تبقى للجملة { $line } ترجمة مع ملاحظة: { $reason }
translate-line-failed = الترجمة: لم تُترجم الجملة { $line }: { $reason }
translate-line-reason = { $line }: { $reason }
translate-lines-rejected = الترجمة: لم تجتز { $bad } من { $total } { $total ->
    [one] جملة
    [two] جملتين
    [few] جمل
    [many] جملة
   *[other] جملة
} الفحص ({ $reasons })
translate-batch-stopped = الترجمة: فشلت دفعة الجمل { $first }..{ $last } ({ $error })؛ توقفت الترجمة
translate-batch-failed = الترجمة: فشلت دفعة الجمل { $first }..{ $last } ({ $error })
translate-layout-no-vision = تخطيط الإطار: تُخطّي (لم يُختر نموذج رؤية أو لا يتوفر)
translate-layout-not-needed = تخطيط الإطار: تُخطّي (الترجمة النصية غير مدمجة في الصورة، فلا حاجة إلى تخطيط)
translate-layout = تخطيط الإطار: sub_style={ $sub_style } titles={ $titles } brands={ $brands }
translate-layout-failed = تخطيط الإطار: تُخطّي ({ $error })
translate-scene-failed = سياق المشهد: تُخطّي ({ $error })
translate-scene-no-vision = سياق المشهد: تُخطّي (لم يُختر نموذج رؤية أو لا يتوفر)
translate-audio-failed = سياق الصوت: تُخطّي ({ $error })
translate-context-trimmed = الترجمة: قُصّت كتلة السياق البالغ طولها { $chars } { $chars ->
    [one] حرف
    [two] حرفين
    [few] أحرف
    [many] حرفًا
   *[other] حرف
} إلى { $budget } (حماية n_ctx)
translate-names-skipped = الترجمة: تُخطّي مسرد الأسماء التلقائي ({ $error })
translate-chunks = الترجمة: { $lines } { $lines ->
    [one] جملة
    [two] جملتان
    [few] جمل
    [many] جملة
   *[other] جملة
} -> { $chunks } { $chunks ->
    [one] جزء
    [two] جزآن
    [few] أجزاء
    [many] جزءًا
   *[other] جزء
} (المسرد: { $terms } { $terms ->
    [one] مصطلح
    [two] مصطلحان
    [few] مصطلحات
    [many] مصطلحًا
   *[other] مصطلح
}، { $names } { $names ->
    [one] اسم
    [two] اسمان
    [few] أسماء
    [many] اسمًا
   *[other] اسم
})
translate-pass-done = الترجمة: تمت، الجمل المترجمة: { $translated } (منها بملاحظة: { $flawed })، والباقية باللغة المصدر: { $untranslated }
glossary-pass = المسرد: تمريرة النموذج { $pass }/{ $passes }
glossary-schema-refused = المسرد: رفض الخادم الردود بمخطط JSON ({ $status })؛ يُطلب JSON كنص
content-type-decided = نوع المحتوى: { $decided ->
    [anime] رسوم متحركة
   *[other] تمثيل حيّ
} ({ $votes } { $votes ->
    [one] إجابة واضحة
    [two] إجابتان واضحتان
    [few] إجابات واضحة
    [many] إجابة واضحة
   *[other] إجابة واضحة
} من { $frames } إطارًا)
line-missing = غير موجودة في الردّ
line-cut = قُطع الردّ عند حد الرموز
line-untranslated = ليست باللغة الهدف
line-echo = تكرّر المصدر
line-too-short = قصيرة جدًا ({ $got } < { $min })
line-too-long = طويلة جدًا ({ $got } > { $max })
line-loop = تدور في حلقة عند «{ $gram }»
line-term-missing = مصطلح المسرد «{ $term }» غير موجود
line-gender = يتحدث المتحدث عن نفسه بصيغة الجنس الآخر: «{ $form }»
line-latin = بقيت كلمة المصدر «{ $word }» دون ترجمة
translate-frame = استخراج إطار من الفيديو: { $error }
translate-audio = سياق الصوت: { $error }
translate-empty = لم يترجم النموذج أيًّا من { $lines } { $lines ->
    [one] جملة
    [two] جملتين
    [few] جمل
    [many] جملة
   *[other] جملة
}؛ آخر سبب: { $reason }
translate-empty-no-reason = لم يترجم النموذج أيًّا من { $lines } { $lines ->
    [one] جملة
    [two] جملتين
    [few] جمل
    [many] جملة
   *[other] جملة
}
translate-contract = ردّ النموذج: { $problem }
translate-contract-answer = ردّ النموذج: { $problem }؛ الردّ: { $answer }
answer-no-json-object = لا يحتوي على كائن JSON
answer-not-json = ليس JSON صالحًا ({ $error })
answer-no-terms = لا يحتوي على قائمة مصطلحات
remix-failed = الريمكس: { $error }
sep-engine-missing = لم يُعثر على محرك الفصل ({ $path })
sep-model-missing = لم يُعثر على نموذج الفصل ({ $path })
sep-spawn = تعذّر تشغيل محرك الفصل: { $error }
sep-engine-failed = فشل محرك الفصل (رمز الخروج { $code }): { $tail }
sep-engine-killed = أُوقف محرك الفصل دون رمز خروج: { $tail }
sep-no-output = لم ينتج محرك الفصل مسار الصوت البشري ({ $path })
sep-audio-io = صوت الفصل: { $error }
sep-fell-back-to-cpu = لم تجد نسخة فصل الصوت البشري الخاصة ببطاقة الرسوميات أي بطاقة وعملت على المعالج ({ $why }). اختر «CPU» أو «تلقائي» لفصل الصوت البشري في الإعدادات، أو تحقق من تعريف بطاقة الرسوميات.
faces-model-missing = لم يُعثر على النموذج ({ $path })
ffmpeg-exit = رمز خروج ffmpeg { $code }: { $tail }
ffmpeg-killed = أُوقف ffmpeg دون رمز خروج: { $tail }
onnx-runtime = بيئة تشغيل ONNX: { $error }
files-error = الملفات: { $error }
model-no-outputs = لم يُعد النموذج أي مخرجات
faces-output-shape = { $model }: شكل مخرجات النموذج غير متوقع { $shape }
faces-output-count = { $model }: المتوقع { $expected } من مخرجات النموذج، لكن وصل { $got }
faces-crop-size = يتوقع تضمين الوجه قصاصة مُحاذاة بحجم 112x112، لكن وصلت { $width }x{ $height }
faces-sample-rate = يجب أن يكون معدل عينات المقطع الصوتي { $expected } هرتز، وهو { $got } هرتز
faces-clip-too-short = المقطع الصوتي قصير جدًا للتحليل
tts-library-load = لم يُحمَّل محرك توليد الصوت: { $error }
tts-cancelled = أُلغي التوليد
tts-generation = فشل التوليد: { $error }
tts-invalid-param = معامل غير صالح لتوليد الصوت: { $error }
tts-streaming-unsupported = لا تدعم مكتبة DLL لهذا المحرك البث
render-higgs-model-failed = تعذّر تحميل نموذج Higgs: { $error }
captions-write-ass = تعذّرت كتابة ملف الترجمة النصية: { $error }
captions-filter-script = تعذّرت كتابة سكربت مرشّح ffmpeg: { $error }
captions-ffmpeg-wait = تعذّر انتظار ffmpeg: { $error }
captions-ffmpeg-timeout = لم ينتهِ ffmpeg خلال { $secs } ث وأُوقف (توقف عن الاستجابة): { $tail }
captions-burn-failed = فشل دمج الترجمة النصية في الصورة: { $tail }
captions-nvenc-driver-old = تعريف NVIDIA أقدم من أن يرمّز الفيديو على بطاقة الرسوميات (NVENC): يلزم الإصدار { $need } أو أحدث. حدّث التعريف من موقع NVIDIA وأعد إنتاج الفيديو
captions-frame-failed = فشل إطار المعاينة: { $tail }
ocr-no-dictionary = ليس لنموذج التعرّف على النص قاموس أحرف
ocr-internal = التعرّف على النص: خطأ داخلي ({ $error })
update-title = تحديث Dub Studio
quit-title = إغلاق Dub Studio؟
quit-running = ما زال الاستوديو يعمل. عدد المهام في قائمة الانتظار أو قيد التنفيذ: { $n }. يوقفها الإغلاق الآن؛ يبقى ما أُنجز في المشروع، وتتابع الدبلجة من هناك بالضغط على «متابعة».
quit-button-close = إغلاق
quit-button-stay = إبقاؤه مفتوحًا
update-open-page = صدر الإصدار { $version }. هل تريد فتح صفحة التنزيل؟
update-install-now = صدر الإصدار { $version }. هل تريد التحديث الآن؟ سيُعاد تشغيل التطبيق.
update-button-open = فتح
update-button-install = تحديث
update-button-later = لاحقًا
update-open-failed = تعذّر فتح { $url }: { $error }
update-failed = لم يُثبَّت التحديث: { $error }
drama-needs-cuda = يحتاج صوت Drama 3 إلى بطاقة NVIDIA تدعم CUDA، ولم يُعثر على أي بطاقة ({ $card }). اختر Higgs.
drama-needs-vram = يحتاج Drama 3 إلى بطاقة رسومات بسعة 6 غيغابايت أو أكثر، وهذه سعتها { $gb } غيغابايت ({ $card }). اختر Higgs.
drama-needs-ram = على بطاقة بسعة أقل من 24 غيغابايت يحتفظ Drama 3 بوحدات الخبراء (experts، 18 غيغابايت) في RAM: يحتاج إلى 32 غيغابايت من RAM، وفي هذا الجهاز { $gb } غيغابايت. اختر Higgs.
render-drama-missing = اختير Drama 3 لكنه غير منزَّل بالكامل: نزّله من النماذج (الصوت) أو اختر Higgs.
render-drama-load-failed = تعذّر تحميل Drama 3: { $error }
render-drama-oom = نفدت ذاكرة الفيديو لدى Drama 3 ({ $error }): أغلق البرامج الأخرى التي تستخدم بطاقة الرسوميات، أو اضبط مقدارًا أصغر في «VRAM لـ Drama 3» في الإعدادات
render-loading-drama = تحميل Drama 3
qwen-needs-cuda = يحتاج صوت Qwen3-TTS إلى بطاقة NVIDIA تدعم CUDA، ولم يُعثر على أي بطاقة ({ $card }). اختر Higgs.
stage-name-sep = فصل الصوت البشري
stage-name-asr = التعرّف على الكلام (Parakeet)
stage-needs-cuda = { $stage }: تختار الإعدادات «GPU (CUDA)»، لكن { $why }. اختر «CPU» أو «تلقائي» لهذه المرحلة في الإعدادات.
stage-gpu-why-no-nvidia = لم يُعثر على تعريف NVIDIA
stage-gpu-why-no-device = تعريف NVIDIA مثبّت ولا يرى أي بطاقة NVIDIA
stage-gpu-why-cuda-init = لا يردّ تعريف NVIDIA ({ $card })
stage-gpu-why-driver-old = يلزم تعريف NVIDIA بالإصدار { $min } أو أحدث، والمثبّت أقدم ({ $card })
stage-gpu-why-gpu-old = البطاقة أقدم من معمارية Turing، وتلزم قدرة حوسبة { $min } أو أعلى ({ $card })
render-qwen-missing = اختير Qwen3-TTS لكنه غير مثبّت بالكامل: نزّله من النماذج (الصوت) أو اختر Higgs.
render-qwen-load-failed = تعذّر تحميل Qwen3-TTS: { $error }
render-loading-qwen = تحميل Qwen3-TTS
render-qwen-voice-other-engine = الصوت { $voice } ينتمي إلى Qwen3-TTS، ومحرك الصوت المختار محرك آخر: اختر Qwen3-TTS في النماذج (الصوت)، أو أعطِ هذه الشخصية صوتًا آخر.
render-supertonic-missing = اختير Supertonic 3 لكنه غير مثبّت: نزّله من النماذج (توليد الصوت) أو اختر صوتًا آخر.
render-loading-supertonic = تحميل Supertonic 3…
render-supertonic-load-failed = لم يُحمَّل Supertonic 3: { $error }
render-loading-audio8 = تحميل Audio8 TTS…
render-audio8-missing = اختير Audio8 TTS لكنه غير منزَّل: نزّله من النماذج (توليد الصوت) أو اختر محركًا آخر.
render-audio8-load-failed = لم يُحمَّل Audio8 TTS: { $error }
render-audio8-model-missing = Audio8 TTS غير منزَّل ({ $path }): نزّله من الإعدادات ← النماذج ← توليد الصوت.
setup-comp-audio8-purpose = نموذج صوت صغير الحجم متعدد اللغات يستنسخ الصوت من عينة دون تدريب؛ محرك بديل لتوليد الصوت.
render-supertonic-voice-other-engine = الصوت { $voice } ينتمي إلى Supertonic 3، ومحرك الصوت المختار محرك آخر: اختر صوتًا من ذلك المحرك أو اختر Supertonic 3.
render-supertonic-no-voice = لا يستنسخ Supertonic 3 الأصوات، و{ $voice } ليس من أصواته.
render-supertonic-voices = لا يستنسخ Supertonic 3 الأصوات — أصوات بحسب جنس المتحدثين (الجنس غير المعروف يأخذ الصوت التالي بالتناوب): { $voices }
render-stress-failed = لم توضع علامات النبر الروسي: { $error }
setup-comp-supertonic3-name = Supertonic 3 (int8)
render-drama-no-ref-text = ليس لمرجع الصوت تفريغ نصي، ولا يستطيع Drama 3 استنساخ صوت بدونه
setup-comp-drama3-purpose = ينطق الترجمة بأصوات الممثلين الأصليين، محرك ثانٍ لبطاقات الرسوميات من 6 غيغابايت؛ وعلى البطاقات الأقل من 24 غيغابايت يحتاج إلى 32 غيغابايت من RAM
setup-comp-qwen3-tts-purpose = ينطق الترجمة بأصوات الممثلين الأصليين أو بتسعة أصوات جاهزة خاصة به؛ محرك ثالث خفيف، نحو 3 غيغابايت من ذاكرة الفيديو على بطاقة NVIDIA
setup-comp-qwen3-tts-engine-name = محرك Qwen3-TTS
setup-comp-qwen3-tts-engine-purpose = المكتبة وبرنامج الترميز 12 Hz اللذان يتحدث بهما Qwen3-TTS، وهما مشتركان بين مستويي التكميم
setup-comp-qwen3-tts-ru-stress-name = النبر الروسي لـ Qwen3-TTS
setup-comp-qwen3-tts-ru-stress-purpose = إضافة صغيرة لدبلجة روسية مستنسخة بـ Qwen3-TTS: علامة + قبل حرف علة في جملة (z+amok) تضع النبر في موضعه تمامًا؛ ولا تتأثر أصوات النموذج الخاصة به
setup-comp-supertonic3-purpose = Supertonic 3: توليد سريع للصوت بعشرة أصوات جاهزة و31 لغة، دون استنساخ
setup-comp-ruaccent-purpose = يضع علامات النبر والحرف ё في النص الروسي ويحلّ المتشابهات الكتابية بحسب السياق
setup-comp-ruaccent-omograph-big-name = نموذج المتشابهات الكتابية الكبير في RUAccent
setup-comp-ruaccent-omograph-big-purpose = نموذج big_poetry من RUAccent بتكميم int8 لقراءة المتشابهات الكتابية بحسب المعنى (замо́к/за́мок، мука́/му́ка): إجابات صحيحة أكثر من النموذج المدمج tiny2 (29 من 33 مقابل 24 في جمل الاختبار)؛ وبعد تنزيله يُستخدم بدلًا منه
render-drama-kept-original = ⚠ المقطع { $line }: ليس لمرجع الصوت تفريغ نصي (لم يُتعرَّف فيه على كلام)، ولا يستطيع Drama 3 الاستنساخ بدونه — يبقى الأصل
acpp-no-server = محرك audio.cpp غير مثبّت ({ $path }): نزّله من الإعدادات ← النماذج
acpp-no-libraries = تنقص محرك audio.cpp مكتبات CUDA ({ $files }): نزّل بيئة تشغيل CUDA من الإعدادات ← النماذج
acpp-no-model = نموذج «{ $model }» لمحرك audio.cpp غير منزَّل: نزّله من الإعدادات ← النماذج
acpp-error = محرك audio.cpp: { $error }
acpp-no-cuda-build = اختيرت بطاقة الرسوميات (CUDA)، لكن لا توجد في هذا الجهاز بطاقة NVIDIA يعمل عليها محرك audio.cpp: تلزم معمارية Maxwell أو أحدث مع تعريف بالإصدار 525 أو أحدث. اختر Vulkan أو المعالج في الإعدادات ← النماذج
setup-comp-audiocpp-build-name = محرك audio.cpp: نسخة { $build }
setup-comp-audiocpp-build-purpose = المحرك المبني لجهاز معالجة آخر: يُنزَّل عند ضبط توليد الصوت أو التعرّف على الكلام عليه في الإعدادات ← النماذج
update-why-audiocpp-server = تعمل أصوات Higgs وCrisperWhisper في خادم audio.cpp بدل المكتبة القديمة: يُنهي الإيقاف الجملة فورًا، وتغادر الأوزان البطاقة عند انتهاء توليد الصوت
update-why-transcribe-own-ggml = يحتفظ محرك التعرّف على الكلام بنسخته الخاصة من ggml، فيعمل بجانب Qwen3-TTS في استوديو واحد؛ مبني لكل معالج يدعم AVX2
update-why-ort-131 = ONNX Runtime 1.31.1 مع ربطه الأحدث بـ Rust: أُصلحت أكثر من 30 حالة سلوك غير معرّف وتسرّبات للذاكرة
update-why-crisperwhisper = التعرّف على لغات أخرى بدل Faster-Whisper: 99 لغة مع طوابع زمنية للكلمات
update-why-langid = يتعرّف على لغة التسجيل لصالح CrisperWhisper عندما تُترك اللغة المصدر على «تلقائي»
update-why-cuda12 = مكتبات CUDA 12.9 لخادم audio.cpp على البطاقات والتعريفات الأقدم
update-why-audiocpp-server-newer = خادم audio.cpp أحدث: يرسل توليد الصوت صوته بتأخير أقل، ولم تعد Higgs وAudio8 وتقسيم المتحدثين (Nemotron) تنسخ البيانات من بطاقة الرسوميات لمجرد السجل
update-why-llama = llama.cpp أحدث للترجمة
update-why-qwen-backends = محرك Qwen3-TTS واحد لكل جهاز: CUDA 13 و12.9، وVulkan للبطاقات من شركات أخرى، والمعالج، وLinux وMac
update-why-bsroformer-studio = نسخة فصل الصوت البشري الخاصة بالاستوديوهات: جاهزة لكل بطاقة NVIDIA مدعومة دون تجميع عند التشغيل الأول، وتعمل على Linux في Ubuntu 22.04 وما بعده
update-why-ffmpeg = FFmpeg أحدث لقراءة الفيديو والصوت وتجميعهما
update-why-ytdlp = yt-dlp أحدث مع deno: المواقع تتغير، وتُنزَّل الروابط بأحدث نسخة
update-why-faster-whisper-gone = حلّ CrisperWhisper محل Faster-Whisper
update-why-parakeet-onnx-gone = يعمل Parakeet على محرك transcribe.cpp؛ ولم تعد نماذج ONNX هذه تُقرأ
update-why-higgs-library-gone = يحلّ خادم audio.cpp محل مكتبة Higgs
update-why-ort-gone = حلّ محله ONNX Runtime 1.31.1
update-why-newer = يستخدم هذا الإصدار نسخة أخرى منه
update-why-unused = لم يعد مستخدمًا

# Google Gemini voicing and the daily cloud limit (as Speech Studio)
cloud-limit-unpriced = الحد اليومي للسحابة للوكلاء هو { $limit } دولار، ولا سعر لهذا التشغيل قبل بدئه
cloud-limit-reached = بُلغ الحد اليومي للسحابة للوكلاء: { $used } من { $limit } دولار
cloud-no-key = اختير { $provider } لكن ليس له مفتاح: أضفه في الإعدادات ← السحابة
google-no-voice = اختر صوت Google Gemini في إعدادات المشروع
google-batch-sending = Google Batch: إرسال الجمل كدفعة واحدة (عددها { $n })
google-batch-waiting = Google Batch: { $state }، الجمل الجاهزة: { $done } من { $total }
google-batch-dead = انتهت دفعة Google Batch { $name } بالحالة { $state } دون نتائج ({ $error })؛ إعادة توليد الصوت ترسل الجمل نفسها كدفعة جديدة
google-batch-unknown = أُرسلت دفعة Google Batch { $name } لكن ضاع ردّها ولا تعرضها Google بعد؛ أعد توليد الصوت لاحقًا (السجل { $journal })
google-batch-many = عدد دفعات Google Batch التي تحمل الاسم { $name }: { $n }؛ عالجها في Google AI Studio (السجل { $journal })
google-batch-queue-full = قائمة انتظار Google Batch لهذا النموذج ممتلئة ولم يُنشأ شيء؛ أعد التشغيل عند انتهاء دفعة جارية: { $error }
google-batch-rejected = رفضت Google الدفعة، ولم يُنشأ شيء ولا يُدفع شيء؛ يمكنك إعادة التشغيل بأمان: { $error }
google-batch-no-row = ليس في نتيجة الدفعة سطر لهذه الجملة
google-retry = Google: فشل { $what } (المحاولة { $attempt } من { $of })، إعادة بعد { $secs } ث: { $error }
google-read-failed = Google: فشل { $what } { $attempts } مرات متتالية: { $error }
google-phrase-failed = لم تولّد Google صوت هذه الجملة: { $error }
google-direct-sending = Google Gemini: عدد الجمل { $n }، والطلبات في الوقت نفسه { $threads }
google-direct-progress = Google Gemini: الجمل { $done } من { $total }
google-err-prepayment = نفد الرصيد المدفوع مسبقًا لواجهة Google Gemini البرمجية — اشحن مشروع المفتاح في Google AI Studio وأعد توليد الصوت
google-err-cap = بلغ مشروع مفتاح Google سقف الإنفاق — ارفع السقف في Google AI Studio أو انتظر الشهر القادم
google-err-key = لم تقبل Google المفتاح — تحقق منه في الإعدادات ← السحابة
google-err-access = ليس لمفتاح Google صلاحية الوصول إلى هذا النموذج — تحقق من مشروع المفتاح في Google AI Studio أو اختر نموذجًا آخر
google-err-rate = حدّت Google من معدل الطلبات — خفّض الطلبات المتوازية في الإعدادات أو ابدأ لاحقًا
google-err-filter = رفضت Google توليد صوت هذه الجملة بموجب قواعد المحتوى لديها — أعد صياغتها أو ولّدها بمحرك آخر
