//! Internationalization (i18n) for the 5 LTR UN official languages:
//! Chinese (简体中文), English, French (Français), Spanish (Español), Russian (Русский).

use serde::{Deserialize, Serialize};

use crate::core::{
    AudioChannels, ConflictPolicy, Container, EncodePreset, FilenameTemplate, FrameRate, HwAccel,
    ImageRotation, ImageSize, Kind, MotionProfile, ProcessPriority, Resolution, SampleRate,
    VideoCodec, AudioTrack,
};

/// Supported UI languages (5 UN official languages).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Lang {
    #[default]
    Zh,
    En,
    Fr,
    Es,
    Ru,
}

impl Lang {
    pub const ALL: [Self; 5] = [Self::Zh, Self::En, Self::Fr, Self::Es, Self::Ru];

    /// Native display name shown in the language selector.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Zh => "简体中文",
            Self::En => "English",
            Self::Fr => "Français",
            Self::Es => "Español",
            Self::Ru => "Русский",
        }
    }
}

/// Strongly-typed translator for a given [`Lang`].
#[derive(Clone, Copy)]
pub struct Tr(pub Lang);

impl Tr {
    #[inline]
    fn pick(self, zh: &'static str, en: &'static str, fr: &'static str, es: &'static str, ru: &'static str) -> &'static str {
        match self.0 {
            Lang::Zh => zh,
            Lang::En => en,
            Lang::Fr => fr,
            Lang::Es => es,
            Lang::Ru => ru,
        }
    }

    // -- Shell & Navigation --

    pub fn app_subtitle(self) -> &'static str {
        self.pick(
            "智能格式转换工作台",
            "Smart Media Converter",
            "Convertisseur multimédia",
            "Conversor multimedia",
            "Умный медиаконвертер",
        )
    }

    pub fn nav_convert(self) -> &'static str {
        self.pick("格式转换", "Convert", "Convertir", "Convertir", "Конвертер")
    }

    pub fn nav_queue(self) -> &'static str {
        self.pick("任务队列", "Queue", "File d'attente", "Cola", "Очередь")
    }

    pub fn nav_settings(self) -> &'static str {
        self.pick("设置", "Settings", "Paramètres", "Ajustes", "Настройки")
    }

    pub fn sub_convert(self) -> &'static str {
        self.pick(
            "拖入视频、音频或图片，自动识别类型并切换对应输出参数；视频也支持一键提取音轨。",
            "Drop video, audio, or images to auto-detect type and output presets. Videos also support one-click audio extraction.",
            "Déposez des vidéos, audios ou images pour détecter automatiquement le type et les réglages. Extraction audio en un clic.",
            "Arrastra videos, audios o imágenes para detectar el tipo automáticamente. Los videos permiten extraer audio en un clic.",
            "Перетащите видео, аудио или изображения — тип и настройки определятся автоматически. Доступно извлечение аудио из видео.",
        )
    }

    pub fn sub_queue(self) -> &'static str {
        self.pick(
            "实时查看转码进度、速度与历史任务。",
            "Monitor live transcoding progress, speed, and completed tasks.",
            "Suivez en direct la progression, la vitesse et l'historique des tâches.",
            "Supervisa el progreso, la velocidad y el historial de tareas en tiempo real.",
            "Отслеживайте прогресс, скорость и историю задач в реальном времени.",
        )
    }

    pub fn sub_settings(self) -> &'static str {
        self.pick(
            "转码引擎、文件命名、冲突策略、性能优先级与外观主题。",
            "Engine paths, file naming, conflict policy, performance, and appearance.",
            "Moteur, nommage, gestion des conflits, performances et apparence.",
            "Motor, nombres de archivo, conflictos, rendimiento y apariencia.",
            "Движок, шаблоны имён, конфликты, производительность и оформление.",
        )
    }

    pub fn engine_ready(self) -> &'static str {
        self.pick("FFmpeg 引擎就绪", "FFmpeg Ready", "FFmpeg prêt", "FFmpeg listo", "FFmpeg готов")
    }

    pub fn engine_missing(self) -> &'static str {
        self.pick("未检测到 FFmpeg", "FFmpeg Not Found", "FFmpeg introuvable", "FFmpeg no encontrado", "FFmpeg не найден")
    }

    // -- Media Kinds --

    pub fn kind_label(self, kind: Kind) -> &'static str {
        match kind {
            Kind::Video => self.pick("视频", "Video", "Vidéo", "Video", "Видео"),
            Kind::Audio => self.pick("音频", "Audio", "Audio", "Audio", "Аудио"),
            Kind::Image => self.pick("图片", "Image", "Image", "Imagen", "Фото"),
        }
    }

    pub fn kind_settings_title(self, kind: Kind) -> &'static str {
        match kind {
            Kind::Video => self.pick("视频输出设置", "Video Output", "Sortie vidéo", "Salida de video", "Настройки видео"),
            Kind::Audio => self.pick("音频输出设置", "Audio Output", "Sortie audio", "Salida de audio", "Настройки аудио"),
            Kind::Image => self.pick("图片输出设置", "Image Output", "Sortie image", "Salida de imagen", "Настройки фото"),
        }
    }

    // -- Converter Page --

    pub fn drop_title(self) -> &'static str {
        self.pick(
            "把视频、音频或图片拖到这里",
            "Drop video, audio, or images here",
            "Déposez vos vidéos, audios ou images ici",
            "Arrastra videos, audios o imágenes aquí",
            "Перетащите видео, аудио или фото сюда",
        )
    }

    pub fn drop_subtitle(self) -> &'static str {
        self.pick(
            "自动识别媒体类型 · 支持混合批量拖入与点击选择",
            "Auto-detects media type · Mixed batch drop or click to browse",
            "Détection automatique · Glisser-déposer mixte ou cliquer pour parcourir",
            "Detección automática · Lotes mixtos o clic para seleccionar",
            "Автоопределение типа · Смешанные пакеты или выбор файлов",
        )
    }

    pub fn staged_header(self, count: usize) -> String {
        match self.0 {
            Lang::Zh => format!("待转换  {count}"),
            Lang::En => format!("Staged  {count}"),
            Lang::Fr => format!("En attente  {count}"),
            Lang::Es => format!("En lista  {count}"),
            Lang::Ru => format!("В списке  {count}"),
        }
    }

    pub fn clear(self) -> &'static str {
        self.pick("清空", "Clear", "Vider", "Vaciar", "Очистить")
    }

    pub fn empty_title(self) -> &'static str {
        self.pick(
            "支持视频 / 音频 / 图片自动识别",
            "Auto-detects Video, Audio & Images",
            "Détection auto Vidéo / Audio / Image",
            "Detección automática de Video / Audio / Imagen",
            "Автоопределение Видео / Аудио / Изображений",
        )
    }

    pub fn probing(self) -> &'static str {
        self.pick("正在探测媒体信息…", "Probing media info…", "Analyse du média…", "Analizando archivo…", "Анализ медиафайла…")
    }

    pub fn unreadable(self, err: &str) -> String {
        match self.0 {
            Lang::Zh => format!("无法读取：{err}"),
            Lang::En => format!("Unreadable: {err}"),
            Lang::Fr => format!("Illisible : {err}"),
            Lang::Es => format!("Ilegible: {err}"),
            Lang::Ru => format!("Ошибка чтения: {err}"),
        }
    }

    pub fn extract_audio(self) -> &'static str {
        self.pick("提取音频", "Extract Audio", "Extraire audio", "Extraer audio", "Извлечь аудио")
    }

    pub fn transcode_video(self) -> &'static str {
        self.pick("视频转码", "Video Mode", "Mode vidéo", "Modo video", "Режим видео")
    }

    pub fn badge_preview(self) -> &'static str {
        self.pick("预设预览", "Preset", "Aperçu", "Preajuste", "Пресет")
    }

    pub fn badge_matched(self, kind: Kind) -> String {
        let k = self.kind_label(kind);
        match self.0 {
            Lang::Zh => format!("已自动匹配{k}"),
            Lang::En => format!("Matched: {k}"),
            Lang::Fr => format!("Détecté : {k}"),
            Lang::Es => format!("Detectado: {k}"),
            Lang::Ru => format!("Тип: {k}"),
        }
    }

    pub fn badge_mixed(self) -> &'static str {
        self.pick("混合批量", "Mixed Batch", "Lot mixte", "Lote mixto", "Смешанный")
    }

    pub fn output_to_source(self) -> &'static str {
        self.pick(
            "输出到：与源文件同目录",
            "Output: Same folder as source",
            "Sortie : Même dossier que la source",
            "Salida: Misma carpeta de origen",
            "Вывод: Папка исходного файла",
        )
    }

    pub fn output_to_dir(self, short: &str) -> String {
        match self.0 {
            Lang::Zh => format!("输出到：{short}"),
            Lang::En => format!("Output: {short}"),
            Lang::Fr => format!("Sortie : {short}"),
            Lang::Es => format!("Salida: {short}"),
            Lang::Ru => format!("Вывод: {short}"),
        }
    }

    pub fn start_convert(self, count: usize) -> String {
        if count == 0 {
            return self
                .pick("开始转换", "Start Conversion", "Lancer la conversion", "Iniciar conversión", "Начать конвертацию")
                .to_owned();
        }
        match self.0 {
            Lang::Zh => format!("开始转换（{count} 个文件）"),
            Lang::En => format!("Start Conversion ({count})"),
            Lang::Fr => format!("Convertir ({count} fichiers)"),
            Lang::Es => format!("Convertir ({count} archivos)"),
            Lang::Ru => format!("Конвертировать ({count})"),
        }
    }

    // -- Output Preset Labels --

    pub fn sec_container(self) -> &'static str {
        self.pick("封装格式", "Container", "Conteneur", "Contenedor", "Контейнер")
    }

    pub fn sec_vcodec(self) -> &'static str {
        self.pick("视频编码", "Video Codec", "Codec vidéo", "Códec de video", "Видеокодек")
    }

    pub fn output_summary(self, label: &str, ext: &str) -> String {
        match self.0 {
            Lang::Zh => format!("输出 {label}，扩展名 .{ext}"),
            Lang::En => format!("Output: {label} (.{ext})"),
            Lang::Fr => format!("Sortie : {label} (.{ext})"),
            Lang::Es => format!("Salida: {label} (.{ext})"),
            Lang::Ru => format!("Вывод: {label} (.{ext})"),
        }
    }

    pub fn sec_preset(self) -> &'static str {
        self.pick("编码速度预设", "Encoding Speed", "Vitesse d'encodage", "Velocidad", "Скорость кодирования")
    }

    pub fn sec_crf(self) -> &'static str {
        self.pick("画质 CRF", "Quality CRF", "Qualité CRF", "Calidad CRF", "Качество CRF")
    }

    pub fn crf_hint(self) -> &'static str {
        self.pick(
            "数值越小画质越高、体积越大（18–26 常用）",
            "Lower = higher quality & larger file (18–26 recommended)",
            "Plus bas = meilleure qualité, fichier plus lourd (18–26)",
            "Menor valor = mayor calidad y tamaño (18–26 habitual)",
            "Меньше = выше качество и размер файла (обычно 18–26)",
        )
    }

    pub fn quality_hint(self) -> &'static str {
        self.pick(
            "数值越高画质越好、体积越大",
            "Higher = better quality & larger file",
            "Plus élevé = meilleure qualité, fichier plus lourd",
            "Mayor valor = mejor calidad y tamaño",
            "Выше = лучше качество и больше размер файла",
        )
    }

    pub fn copy_hint(self) -> &'static str {
        self.pick(
            "流复制直接重封装视频流，零画质损失且极速完成。",
            "Stream copy remuxes video losslessly at maximum speed.",
            "La copie de flux remuxe sans perte à vitesse maximale.",
            "La copia de flujo remultiplexa sin pérdida a máxima velocidad.",
            "Копирование потока меняет контейнер без потерь и перекодирования.",
        )
    }

    pub fn gif_hint(self) -> &'static str {
        self.pick(
            "自动生成自适应调色板（palettegen），画质清晰无噪点。",
            "Uses adaptive palettegen/paletteuse for crisp animated GIFs.",
            "Palette adaptative (palettegen) pour des GIF nets.",
            "Genera paleta adaptativa (palettegen) para GIFs nítidos.",
            "Адаптивная палитра (palettegen) для чётких GIF-анимаций.",
        )
    }

    pub fn prores_hint(self) -> &'static str {
        self.pick(
            "ProRes 422 HQ 为固定高质量中间编码，无需质量参数。",
            "ProRes 422 HQ uses a fixed high-quality editing profile.",
            "ProRes 422 HQ utilise un profil haute qualité fixe.",
            "ProRes 422 HQ usa un perfil fijo de alta calidad.",
            "ProRes 422 HQ использует фиксированный профиль высокого качества.",
        )
    }

    pub fn sec_resolution(self) -> &'static str {
        self.pick("分辨率", "Resolution", "Résolution", "Resolución", "Разрешение")
    }

    pub fn sec_fps(self) -> &'static str {
        self.pick("帧率", "Frame Rate", "Images/s (FPS)", "Fotogramas (FPS)", "Частота кадров")
    }

    pub fn sec_audio_track(self) -> &'static str {
        self.pick("音轨处理", "Audio Track", "Piste audio", "Pista de audio", "Аудиодорожка")
    }

    pub fn gpu_accel(self) -> &'static str {
        self.pick("GPU 硬件加速", "GPU Acceleration", "Accélération GPU", "Aceleración GPU", "Аппаратное ускорение GPU")
    }

    pub fn gpu_accel_desc(self, hw: HwAccel) -> String {
        let name = self.hw_accel(hw);
        match self.0 {
            Lang::Zh => format!("当前后端：{name}（可在「设置」切换）"),
            Lang::En => format!("Backend: {name} (change in Settings)"),
            Lang::Fr => format!("Moteur : {name} (modifiable dans Paramètres)"),
            Lang::Es => format!("Motor: {name} (cambiar en Ajustes)"),
            Lang::Ru => format!("Движок: {name} (меняется в Настройках)"),
        }
    }

    pub fn sec_format(self) -> &'static str {
        self.pick("输出格式", "Output Format", "Format de sortie", "Formato de salida", "Формат вывода")
    }

    pub fn sec_bitrate(self) -> &'static str {
        self.pick("码率", "Bitrate", "Débit", "Tasa de bits", "Битрейт")
    }

    pub fn lossless_audio_hint(self) -> &'static str {
        self.pick(
            "无损/可变码率格式，由编码器自动决定码率。",
            "Lossless or VBR format; bitrate is managed automatically.",
            "Format sans perte ou VBR ; débit géré automatiquement.",
            "Formato sin pérdida o VBR; tasa gestionada automáticamente.",
            "Формат без потерь или VBR; битрейт выбирается автоматически.",
        )
    }

    pub fn sec_sample_rate(self) -> &'static str {
        self.pick("采样率", "Sample Rate", "Fréquence", "Frecuencia", "Частота дискретизации")
    }

    pub fn sec_channels(self) -> &'static str {
        self.pick("声道布局", "Channels", "Canaux", "Canales", "Каналы")
    }

    pub fn loudnorm_title(self) -> &'static str {
        self.pick("响度标准化", "Loudness Normalize", "Normalisation", "Normalizar volumen", "Нормализация громкости")
    }

    pub fn loudnorm_desc(self) -> &'static str {
        self.pick(
            "应用 EBU R128 loudnorm，均衡音量起伏",
            "Apply EBU R128 loudnorm for balanced audio volume",
            "Applique EBU R128 loudnorm pour équilibrer le volume",
            "Aplica EBU R128 loudnorm para equilibrar el volumen",
            "Применяет EBU R128 loudnorm для выравнивания громкости",
        )
    }

    pub fn sec_img_quality(self) -> &'static str {
        self.pick("压缩质量", "Quality", "Qualité", "Calidad", "Качество")
    }

    pub fn lossless_img_hint(self) -> &'static str {
        self.pick(
            "当前格式为无损或固定编码，无需质量滑块。",
            "Lossless or fixed format; quality slider does not apply.",
            "Format sans perte ou fixe ; curseur de qualité inactif.",
            "Formato sin pérdida o fijo; no usa control de calidad.",
            "Формат без потерь; ползунок качества не применяется.",
        )
    }

    pub fn sec_img_size(self) -> &'static str {
        self.pick("输出尺寸", "Dimensions", "Dimensions", "Tamaño", "Размер")
    }

    pub fn width_px(self) -> &'static str {
        self.pick("宽度 px", "Width px", "Largeur px", "Ancho px", "Ширина px")
    }

    pub fn height_px(self) -> &'static str {
        self.pick("高度 px", "Height px", "Hauteur px", "Alto px", "Высота px")
    }

    pub fn custom_scale_hint(self, w: u32, h: u32) -> String {
        match self.0 {
            Lang::Zh => format!("将缩放到 {w} × {h}（16–8192，自动对齐偶数）"),
            Lang::En => format!("Scales to {w} × {h} (16–8192, even-aligned)"),
            Lang::Fr => format!("Redimensionné à {w} × {h} (16–8192, pair)"),
            Lang::Es => format!("Escala a {w} × {h} (16–8192, par)"),
            Lang::Ru => format!("Масштаб {w} × {h} (16–8192, кратно 2)"),
        }
    }

    pub fn sec_rotation(self) -> &'static str {
        self.pick("旋转方向", "Rotation", "Rotation", "Rotación", "Поворот")
    }

    pub fn strip_exif_title(self) -> &'static str {
        self.pick("清除 EXIF 元数据", "Strip EXIF Metadata", "Supprimer EXIF", "Eliminar metadatos EXIF", "Удалить EXIF")
    }

    pub fn strip_exif_desc(self) -> &'static str {
        self.pick(
            "移除拍摄设备与定位信息，保护隐私",
            "Remove camera and GPS tags for privacy",
            "Retire les infos appareil et GPS pour la confidentialité",
            "Elimina datos de cámara y ubicación por privacidad",
            "Удаляет данные камеры и геолокации для приватности",
        )
    }

    // -- Enum translations --

    pub fn container(self, c: Container) -> &'static str {
        match c {
            Container::Gif => self.pick("GIF 动图", "Animated GIF", "GIF animé", "GIF animado", "GIF-анимация"),
            _ => c.label(),
        }
    }

    pub fn vcodec(self, c: VideoCodec) -> &'static str {
        match c {
            VideoCodec::Copy => self.pick("流复制（无损换封装）", "Stream Copy (Lossless)", "Copie de flux (sans perte)", "Copia de flujo (sin pérdida)", "Копия потока (без потерь)"),
            _ => c.label(),
        }
    }

    pub fn encode_preset(self, p: EncodePreset) -> &'static str {
        match p {
            EncodePreset::Ultrafast => self.pick("极快", "Ultra", "Rapide+", "Rápido+", "Ультра"),
            EncodePreset::Fast => self.pick("快速", "Fast", "Rapide", "Rápido", "Быстро"),
            EncodePreset::Medium => self.pick("均衡", "Balanced", "Équilibré", "Medio", "Баланс"),
            EncodePreset::Slow => self.pick("精细", "Quality", "Fin", "Fino", "Точно"),
        }
    }

    pub fn resolution(self, r: Resolution) -> &'static str {
        match r {
            Resolution::Source => self.pick("原始", "Source", "Source", "Original", "Исход."),
            _ => r.label(),
        }
    }

    pub fn fps(self, f: FrameRate) -> &'static str {
        match f {
            FrameRate::Source => self.pick("原始", "Auto", "Auto", "Orig.", "Авто"),
            _ => f.label(),
        }
    }

    pub fn audio_track(self, a: AudioTrack) -> &'static str {
        match a {
            AudioTrack::Copy => self.pick("原样", "Copy", "Copie", "Copiar", "Копия"),
            AudioTrack::Mute => self.pick("静音", "Mute", "Muet", "Silencio", "Без звука"),
            _ => a.label(),
        }
    }

    pub fn sample_rate(self, s: SampleRate) -> &'static str {
        match s {
            SampleRate::Source => self.pick("原始", "Source", "Source", "Orig.", "Исход."),
            _ => s.label(),
        }
    }

    pub fn audio_channels(self, c: AudioChannels) -> &'static str {
        match c {
            AudioChannels::Source => self.pick("原始", "Source", "Source", "Original", "Исход."),
            AudioChannels::Stereo => self.pick("立体声", "Stereo", "Stéréo", "Estéreo", "Стерео"),
            AudioChannels::Mono => self.pick("单声道", "Mono", "Mono", "Mono", "Моно"),
        }
    }

    pub fn img_size(self, s: ImageSize) -> &'static str {
        match s {
            ImageSize::Source => self.pick("原始", "Original", "Original", "Original", "Исход."),
            ImageSize::Long4096 => self.pick("长边 4096", "4096px", "4096 px", "4096 px", "4096 px"),
            ImageSize::Long2048 => self.pick("长边 2048", "2048px", "2048 px", "2048 px", "2048 px"),
            ImageSize::Long1080 => self.pick("长边 1080", "1080px", "1080 px", "1080 px", "1080 px"),
            ImageSize::Half => "50%",
            ImageSize::Custom => self.pick("自定义", "Custom", "Perso", "Custom", "Свой"),
        }
    }

    pub fn img_rotation(self, r: ImageRotation) -> &'static str {
        match r {
            ImageRotation::None => self.pick("不旋转", "None", "Aucune", "Sin giro", "Без поворота"),
            ImageRotation::Cw90 => self.pick("顺时针 90°", "90° CW", "90° hor.", "90° der.", "90° вправо"),
            ImageRotation::Deg180 => "180°",
            ImageRotation::Ccw90 => self.pick("逆时针 90°", "90° CCW", "90° anti.", "90° izq.", "90° влево"),
        }
    }

    pub fn hw_accel(self, h: HwAccel) -> &'static str {
        match h {
            HwAccel::Auto => self.pick("自动", "Auto", "Auto", "Auto", "Авто"),
            HwAccel::CpuOnly => self.pick("仅 CPU", "CPU Only", "CPU seul", "Solo CPU", "Только CPU"),
            _ => h.label(),
        }
    }

    pub fn filename_template(self, t: FilenameTemplate) -> &'static str {
        match t {
            FilenameTemplate::Original => self.pick("保持原名", "Original", "Original", "Original", "Исходное"),
            FilenameTemplate::ConvertedSuffix => self.pick("原名_converted", "_converted", "_converted", "_converted", "_converted"),
            FilenameTemplate::FormatSuffix => self.pick("原名_格式", "_format", "_format", "_formato", "_формат"),
            FilenameTemplate::CustomSuffix => self.pick("自定义后缀", "Custom", "Perso", "Perso", "Свой суффикс"),
        }
    }

    pub fn conflict_policy(self, p: ConflictPolicy) -> &'static str {
        match p {
            ConflictPolicy::Rename => self.pick("自动重命名", "Auto Rename", "Renommer", "Renombrar", "Переименовать"),
            ConflictPolicy::Overwrite => self.pick("覆盖同名", "Overwrite", "Écraser", "Sobrescribir", "Перезаписать"),
            ConflictPolicy::Skip => self.pick("跳过已存在", "Skip", "Ignorer", "Omitir", "Пропустить"),
        }
    }

    pub fn priority(self, p: ProcessPriority) -> &'static str {
        match p {
            ProcessPriority::BelowNormal => self.pick("低（后台）", "Low (BG)", "Basse", "Baja", "Низкий"),
            ProcessPriority::Normal => self.pick("正常", "Normal", "Normale", "Normal", "Обычный"),
            ProcessPriority::AboveNormal => self.pick("高", "High", "Haute", "Alta", "Высокий"),
        }
    }

    pub fn motion(self, m: MotionProfile) -> &'static str {
        match m {
            MotionProfile::Expressive => self.pick("Expressive 灵动", "Expressive", "Expressif", "Expresivo", "Expressive"),
            MotionProfile::Standard => self.pick("Standard 克制", "Standard", "Standard", "Estándar", "Стандарт"),
            MotionProfile::Reduced => self.pick("减少动效", "Reduced", "Réduit", "Reducido", "Минимум"),
        }
    }

    pub fn seed_name(self, idx: usize) -> &'static str {
        match idx {
            0 => self.pick("紫罗兰", "Violet", "Violet", "Violeta", "Фиолетовый"),
            1 => self.pick("青绿", "Teal", "Turquoise", "Turquesa", "Бирюзовый"),
            2 => self.pick("玫红", "Rose", "Rose", "Rosa", "Розовый"),
            3 => self.pick("湖蓝", "Blue", "Bleu", "Azul", "Синий"),
            4 => self.pick("琥珀", "Amber", "Ambre", "Ámbar", "Янтарный"),
            _ => self.pick("森林绿", "Green", "Vert", "Verde", "Зелёный"),
        }
    }

    // -- Queue Page --

    pub fn queue_summary(self, pending: usize, done: usize, total: usize) -> String {
        match self.0 {
            Lang::Zh => format!("{pending} 进行中 · {done} 已完成 · 共 {total} 个"),
            Lang::En => format!("{pending} active · {done} done · {total} total"),
            Lang::Fr => format!("{pending} en cours · {done} terminés · {total} au total"),
            Lang::Es => format!("{pending} activos · {done} listos · {total} en total"),
            Lang::Ru => format!("{pending} в работе · {done} готово · всего {total}"),
        }
    }

    pub fn clear_finished(self) -> &'static str {
        self.pick("清空已完成", "Clear Finished", "Effacer terminés", "Limpiar terminados", "Очистить готовые")
    }

    pub fn queue_empty_title(self) -> &'static str {
        self.pick("任务队列为空", "Queue is Empty", "File d'attente vide", "La cola está vacía", "Очередь пуста")
    }

    pub fn queue_empty_desc(self) -> &'static str {
        self.pick(
            "前往「格式转换」拖入任意媒体文件并点击开始转换。",
            "Go to Convert, drop any media files, and start converting.",
            "Allez dans Convertir, déposez vos fichiers et lancez la conversion.",
            "Ve a Convertir, arrastra tus archivos y comienza la conversión.",
            "Перейдите в Конвертер, добавьте файлы и начните обработку.",
        )
    }

    pub fn go_add_files(self) -> &'static str {
        self.pick("去添加文件", "Add Files", "Ajouter des fichiers", "Añadir archivos", "Добавить файлы")
    }

    pub fn status_queued(self) -> &'static str {
        self.pick("排队中", "Queued", "En file", "En cola", "В очереди")
    }

    pub fn status_running_pct(self, pct: f32) -> String {
        let p = (pct * 100.0).round() as i32;
        match self.0 {
            Lang::Zh => format!("转换中 {p}%"),
            Lang::En => format!("Running {p}%"),
            Lang::Fr => format!("En cours {p}%"),
            Lang::Es => format!("Convirtiendo {p}%"),
            Lang::Ru => format!("Обработка {p}%"),
        }
    }

    pub fn status_done(self) -> &'static str {
        self.pick("已完成", "Done", "Terminé", "Listo", "Готово")
    }

    pub fn status_failed(self) -> &'static str {
        self.pick("失败", "Failed", "Échec", "Error", "Ошибка")
    }

    pub fn status_canceled(self) -> &'static str {
        self.pick("已取消", "Canceled", "Annulé", "Cancelado", "Отменено")
    }

    pub fn detail_queued(self) -> &'static str {
        self.pick("等待空闲编码槽位", "Waiting for worker slot", "En attente d'un slot", "Esperando turno", "Ожидание свободного слота")
    }

    pub fn detail_canceled(self) -> &'static str {
        self.pick("任务已取消", "Canceled by user", "Annulé par l'utilisateur", "Cancelado por el usuario", "Отменено пользователем")
    }

    pub fn detail_done(self, path: &str) -> String {
        match self.0 {
            Lang::Zh => format!("已输出至 {path}"),
            Lang::En => format!("Saved to {path}"),
            Lang::Fr => format!("Enregistré : {path}"),
            Lang::Es => format!("Guardado en {path}"),
            Lang::Ru => format!("Сохранено: {path}"),
        }
    }

    pub fn detail_speed_eta(self, speed: &str, eta: Option<&str>) -> String {
        let mut parts = Vec::new();
        if !speed.is_empty() {
            parts.push(match self.0 {
                Lang::Zh => format!("速度 {speed}"),
                Lang::En => format!("Speed {speed}"),
                Lang::Fr => format!("Vitesse {speed}"),
                Lang::Es => format!("Vel. {speed}"),
                Lang::Ru => format!("Скор. {speed}"),
            });
        }
        if let Some(e) = eta {
            parts.push(match self.0 {
                Lang::Zh => format!("剩余 {e}"),
                Lang::En => format!("ETA {e}"),
                Lang::Fr => format!("Reste {e}"),
                Lang::Es => format!("Resta {e}"),
                Lang::Ru => format!("Ост. {e}"),
            });
        }
        parts.join(" · ")
    }

    // -- Settings Page --

    pub fn card_engine(self) -> &'static str {
        self.pick("转码引擎", "Transcoding Engine", "Moteur d'encodage", "Motor de conversión", "Движок кодирования")
    }

    pub fn ffmpeg_ok(self) -> &'static str {
        self.pick("ffmpeg 就绪", "ffmpeg Ready", "ffmpeg prêt", "ffmpeg listo", "ffmpeg готов")
    }

    pub fn ffmpeg_err(self) -> &'static str {
        self.pick("未找到 ffmpeg", "ffmpeg Missing", "ffmpeg manquant", "Falta ffmpeg", "Нет ffmpeg")
    }

    pub fn ffprobe_ok(self) -> &'static str {
        self.pick("ffprobe 就绪", "ffprobe Ready", "ffprobe prêt", "ffprobe listo", "ffprobe готов")
    }

    pub fn ffprobe_err(self) -> &'static str {
        self.pick("缺少 ffprobe", "ffprobe Missing", "ffprobe manquant", "Falta ffprobe", "Нет ffprobe")
    }

    pub fn version_probing(self) -> &'static str {
        self.pick("正在检测版本…", "Detecting version…", "Détection de la version…", "Detectando versión…", "Определение версии…")
    }

    pub fn ffmpeg_path_lbl(self) -> &'static str {
        self.pick("ffmpeg 可执行文件路径", "ffmpeg Executable Path", "Chemin de ffmpeg", "Ruta de ffmpeg", "Путь к ffmpeg")
    }

    pub fn ffprobe_path_lbl(self) -> &'static str {
        self.pick("ffprobe 可执行文件路径", "ffprobe Executable Path", "Chemin de ffprobe", "Ruta de ffprobe", "Путь к ffprobe")
    }

    pub fn auto_detect(self) -> &'static str {
        self.pick("自动检测", "Auto Detect", "Détecter", "Detectar", "Автопоиск")
    }

    pub fn hw_pref_lbl(self) -> &'static str {
        self.pick("硬件编码后端偏好", "Hardware Encoder Backend", "Encodeur matériel", "Codificador hardware", "Аппаратный кодер")
    }

    pub fn extra_args_lbl(self) -> &'static str {
        self.pick("自定义附加 FFmpeg 参数（可选）", "Extra FFmpeg Arguments (Optional)", "Arguments FFmpeg supplémentaires", "Argumentos extra de FFmpeg", "Доп. аргументы FFmpeg")
    }

    pub fn card_output(self) -> &'static str {
        self.pick("输出与文件命名", "Output & Naming", "Sortie et nommage", "Salida y nombres", "Вывод и имена файлов")
    }

    pub fn default_out_lbl(self) -> &'static str {
        self.pick("默认输出目录", "Default Output Folder", "Dossier de sortie", "Carpeta de salida", "Папка вывода по умолчанию")
    }

    pub fn default_out_hint(self) -> &'static str {
        self.pick("留空 = 与源文件同目录", "Empty = same folder as source", "Vide = même dossier que la source", "Vacío = misma carpeta origen", "Пусто = папка исходника")
    }

    pub fn reset_same_dir(self) -> &'static str {
        self.pick("恢复同目录", "Use Source", "Dossier source", "Usar origen", "К исходнику")
    }

    pub fn name_tpl_lbl(self) -> &'static str {
        self.pick("输出文件命名模板", "Filename Template", "Modèle de nom", "Plantilla de nombre", "Шаблон имени файла")
    }

    pub fn conflict_lbl(self) -> &'static str {
        self.pick("同名文件冲突策略", "File Conflict Policy", "En cas de conflit", "Política de conflictos", "При совпадении имён")
    }

    pub fn preserve_meta_title(self) -> &'static str {
        self.pick("保留原始元数据", "Preserve Metadata", "Conserver les métadonnées", "Conservar metadatos", "Сохранять метаданные")
    }

    pub fn preserve_meta_desc(self) -> &'static str {
        self.pick(
            "保留媒体标题、封面与 EXIF 信息（图片页单独清除优先）",
            "Keep titles, cover art, and EXIF tags unless stripped per image",
            "Conserve titres, pochettes et EXIF sauf suppression par image",
            "Mantiene títulos, portadas y EXIF salvo que se borren en imagen",
            "Сохраняет теги, обложки и EXIF (если не отключено для фото)",
        )
    }

    pub fn reveal_done_title(self) -> &'static str {
        self.pick("完成后自动定位文件", "Reveal Output When Done", "Ouvrir le dossier à la fin", "Mostrar archivo al terminar", "Показать файл по завершении")
    }

    pub fn reveal_done_desc(self) -> &'static str {
        self.pick(
            "任务成功完成后在资源管理器中选中输出文件",
            "Select the converted file in Explorer after success",
            "Sélectionne le fichier converti dans l'Explorateur",
            "Selecciona el archivo convertido en el Explorador",
            "Выделяет готовый файл в Проводнике после завершения",
        )
    }

    pub fn del_src_title(self) -> &'static str {
        self.pick("转换成功后删除源文件", "Delete Source After Success", "Supprimer la source après succès", "Eliminar origen al terminar", "Удалять исходник после успеха")
    }

    pub fn del_src_desc(self) -> &'static str {
        self.pick(
            "谨慎开启：仅当输出文件成功生成且路径不同时生效",
            "Use with care: deletes source only when output succeeds at a different path",
            "Prudence : supprime uniquement si la sortie réussit ailleurs",
            "Precaución: solo borra si la salida se crea en otra ruta",
            "Осторожно: удаляет исходник только при успешном сохранении в другой файл",
        )
    }

    pub fn card_perf(self) -> &'static str {
        self.pick("性能与队列", "Performance & Queue", "Performances et file", "Rendimiento y cola", "Производительность и очередь")
    }

    pub fn concurrency_lbl(self) -> &'static str {
        self.pick("最大并发转码任务数", "Max Concurrent Jobs", "Tâches simultanées max", "Tareas simultáneas máx.", "Макс. параллельных задач")
    }

    pub fn concurrency_hint(self) -> &'static str {
        self.pick(
            "图片批量与 GPU 硬编可适当调高；CPU 软编 x265 / AV1 建议 1–2 个。",
            "Higher works great for images & GPU; keep 1–2 for CPU x265/AV1.",
            "Plus élevé pour images/GPU ; 1–2 recommandé pour x265/AV1 CPU.",
            "Más alto para imágenes/GPU; 1–2 recomendado para x265/AV1 CPU.",
            "Выше для фото и GPU; для CPU x265/AV1 рекомендуется 1–2.",
        )
    }

    pub fn priority_lbl(self) -> &'static str {
        self.pick("转码进程优先级", "Process Priority", "Priorité du processus", "Prioridad del proceso", "Приоритет процесса")
    }

    pub fn auto_queue_title(self) -> &'static str {
        self.pick("开始转换后自动跳转到队列页", "Switch to Queue on Start", "Ouvrir la file au lancement", "Ir a la cola al iniciar", "Переходить в очередь при старте")
    }

    pub fn auto_queue_desc(self) -> &'static str {
        self.pick(
            "方便实时查看转码进度与速度",
            "Jump straight to live progress when starting a batch",
            "Affiche directement la progression en direct",
            "Muestra el progreso en vivo al iniciar un lote",
            "Сразу открывает экран прогресса после запуска",
        )
    }

    pub fn auto_clear_title(self) -> &'static str {
        self.pick("自动清理已完成任务", "Auto-Clear Completed Jobs", "Effacer auto les tâches finies", "Limpiar tareas completadas", "Автоочистка готовых задач")
    }

    pub fn auto_clear_desc(self) -> &'static str {
        self.pick(
            "任务成功完成后自动移出队列列表",
            "Automatically remove succeeded jobs from the queue",
            "Retire automatiquement les tâches réussies de la file",
            "Elimina automáticamente las tareas completadas",
            "Автоматически убирает завершённые задачи из списка",
        )
    }

    pub fn card_appearance(self) -> &'static str {
        self.pick("外观与语言", "Appearance & Language", "Apparence et langue", "Apariencia e idioma", "Оформление и язык")
    }

    pub fn language_lbl(self) -> &'static str {
        self.pick("界面语言（联合国官方语）", "Interface Language", "Langue de l'interface", "Idioma de la interfaz", "Язык интерфейса")
    }

    pub fn seed_lbl(self) -> &'static str {
        self.pick("Material You 主题种子色", "Material You Seed Color", "Couleur thème Material You", "Color semilla Material You", "Основной цвет Material You")
    }

    pub fn dark_mode_title(self) -> &'static str {
        self.pick("深色模式", "Dark Mode", "Mode sombre", "Modo oscuro", "Тёмная тема")
    }

    pub fn dark_mode_desc(self) -> &'static str {
        self.pick(
            "按 Material Design 3 深色语义角色完整映射",
            "Full Material Design 3 dark tonal role mapping",
            "Palette sombre complète Material Design 3",
            "Mapeo completo de roles oscuros Material Design 3",
            "Полная тёмная палитра Material Design 3",
        )
    }

    pub fn motion_lbl(self) -> &'static str {
        self.pick("弹簧动效方案", "Motion Profile", "Profil d'animation", "Perfil de movimiento", "Профиль анимаций")
    }

    pub fn splash_title(self) -> &'static str {
        self.pick("启动时播放开场动画", "Launch Splash Animation", "Animation de démarrage", "Animación de inicio", "Анимация запуска")
    }

    pub fn splash_desc(self) -> &'static str {
        self.pick(
            "使用 M3 容器变换与多边形形变启动画面",
            "Play M3 container-transform morphing polygon splash on startup",
            "Affiche la transformation de conteneur M3 au démarrage",
            "Muestra la transición de contenedor M3 al iniciar",
            "Показывает M3-анимацию контейнера при запуске",
        )
    }

    pub fn card_about(self) -> &'static str {
        self.pick("关于与配置", "About & Config", "À propos et config", "Acerca de y config", "О программе")
    }

    pub fn about_line1(self) -> &'static str {
        self.pick(
            "Formatmos 0.2.0 · Material Design 3 Expressive · Rust + egui/wgpu · 本机 FFmpeg 引擎。",
            "Formatmos 0.2.0 · Material Design 3 Expressive · Rust + egui/wgpu · Local FFmpeg engine.",
            "Formatmos 0.2.0 · Material Design 3 Expressive · Rust + egui/wgpu · Moteur FFmpeg local.",
            "Formatmos 0.2.0 · Material Design 3 Expressive · Rust + egui/wgpu · Motor FFmpeg local.",
            "Formatmos 0.2.0 · Material Design 3 Expressive · Rust + egui/wgpu · Локальный FFmpeg.",
        )
    }

    pub fn about_line2(self) -> &'static str {
        self.pick(
            "所有媒体转码均在本地离线完成，不上传任何文件。",
            "All media conversions run 100% locally offline. No files are ever uploaded.",
            "Toutes les conversions sont effectuées hors ligne en local. Aucun envoi.",
            "Todas las conversiones se realizan localmente sin conexión. Nada se sube.",
            "Все преобразования выполняются локально и офлайн. Файлы никуда не отправляются.",
        )
    }

    pub fn open_config_dir(self) -> &'static str {
        self.pick("打开配置目录", "Open Config Folder", "Ouvrir config", "Abrir configuración", "Папка настроек")
    }

    pub fn reset_defaults(self) -> &'static str {
        self.pick("恢复默认设置", "Reset Defaults", "Réinitialiser", "Restablecer", "Сбросить настройки")
    }

    pub fn toast_reset_done(self) -> &'static str {
        self.pick(
            "已恢复默认设置（保留引擎路径）",
            "Settings reset to defaults (engine paths kept)",
            "Paramètres réinitialisés (chemins conservés)",
            "Ajustes restablecidos (rutas conservadas)",
            "Настройки сброшены (пути к движку сохранены)",
        )
    }
}
