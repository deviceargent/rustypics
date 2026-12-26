// App GUI de Windows: sin ventana de consola detrás.
#![windows_subsystem = "windows"]

//! Visor de imágenes nativo y ultraligero para Windows.
//!
//! Stack: eframe/egui 0.31 + image 0.25 + webp-animation + rfd + trash.
//! Estética: barra de controles inspirada en el Visualizador de fotos de
//! Windows 7, íconos estilo Windows Live Messenger 2009 incrustados con
//! include_bytes!.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};

use eframe::egui::{
    self, Align2, Color32, ColorImage, Context, CornerRadius, FontId, Frame, Key, LayerId, Order,
    Painter, Pos2, Rect, RichText, Sense, Shape, Stroke, TextureHandle, TextureOptions, Vec2,
};

/// rgba(15, 15, 18, 215) premultiplicado: acrílico negro semitransparente.
/// (from_rgba_unmultiplied no es const en egui 0.31, así que se calcula a mano.)
const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color32 {
    let ar = a as u16;
    Color32::from_rgba_premultiplied(
        ((r as u16 * ar + 127) / 255) as u8,
        ((g as u16 * ar + 127) / 255) as u8,
        ((b as u16 * ar + 127) / 255) as u8,
        a,
    )
}

// ---------------------------------------------------------------------------
// Íconos incrustados (SVG estilo WLM 2009) — se sirven desde memoria con
// ctx.include_bytes, sin tocar disco.
// ---------------------------------------------------------------------------
const ICON_PREV: &[u8] = include_bytes!("../assets/icons/prev.svg");
const ICON_NEXT: &[u8] = include_bytes!("../assets/icons/next.svg");
const ICON_PLAY: &[u8] = include_bytes!("../assets/icons/play.svg");
const ICON_PAUSE: &[u8] = include_bytes!("../assets/icons/pause.svg");
const ICON_ZOOM_IN: &[u8] = include_bytes!("../assets/icons/zoom_in.svg");
const ICON_ZOOM_OUT: &[u8] = include_bytes!("../assets/icons/zoom_out.svg");
const ICON_FIT: &[u8] = include_bytes!("../assets/icons/fit.svg");
const ICON_ROTATE_CCW: &[u8] = include_bytes!("../assets/icons/rotate_ccw.svg");
const ICON_ROTATE_CW: &[u8] = include_bytes!("../assets/icons/rotate_cw.svg");
const ICON_DELETE: &[u8] = include_bytes!("../assets/icons/delete.svg");
const ICON_OPEN: &[u8] = include_bytes!("../assets/icons/open.svg");
const ICON_WALLPAPER: &[u8] = include_bytes!("../assets/icons/wallpaper.svg");
/// Cámara de contorno + obturador [ O ] en óxido (escritorio / barra de título).
const APP_ICON_RUST_PNG: &[u8] = include_bytes!("../assets/icons/app_rust_256.png");
/// Versión plana en ladrillo de arcilla vibrante (engranaje de opciones).
const ICON_SETTINGS: &[u8] = include_bytes!("../assets/icons/settings.svg");

// ---------------------------------------------------------------------------
// Idioma: español para hosts en español, inglés para el resto.
// ---------------------------------------------------------------------------
#[derive(Clone, Copy, PartialEq, Eq)]
enum Lang {
    Es,
    En,
}

impl Lang {
    /// Detecta el idioma del host: "es"/"es-AR"/… → Español; todo lo demás →
    /// inglés (sin más localizaciones por ahora).
    fn from_host() -> Self {
        let code = std::env::var("LANG")
            .or_else(|_| std::env::var("LC_ALL"))
            .or_else(|_| std::env::var("LC_MESSAGES"))
            .unwrap_or_default()
            .to_ascii_lowercase();
        if code.starts_with("es") {
            Lang::Es
        } else {
            Lang::En
        }
    }
}

/// Textos de la interfaz, por idioma.
struct Tr {
    // estado / errores
    status_open_hint: &'static str,
    st_no_images: &'static str,
    st_loading: &'static str,
    st_decode_error: &'static str,
    st_animated: &'static str,
    st_deleted: &'static str,
    st_folder_empty: &'static str,
    st_wallpaper_ok: &'static str,
    err_not_exists: &'static str,
    err_unsupported: &'static str,
    err_decode: &'static str,
    err_trash: &'static str,
    err_wallpaper: &'static str,
    // diálogos
    dlg_open_title: &'static str,
    dlg_filter: &'static str,
    dlg_delete_title: &'static str,
    dlg_delete_q: &'static str,
    dlg_wallpaper_title: &'static str,
    dlg_wallpaper_q: &'static str,
    btn_move: &'static str,
    btn_apply: &'static str,
    btn_cancel: &'static str,
    dlg_hint: &'static str,
    // tooltips
    tip_open: &'static str,
    tip_zoom_out: &'static str,
    tip_zoom_in: &'static str,
    tip_fit: &'static str,
    tip_prev: &'static str,
    tip_next: &'static str,
    tip_pause: &'static str,
    tip_play: &'static str,
    tip_no_anim: &'static str,
    tip_rot_ccw: &'static str,
    tip_rot_cw: &'static str,
    tip_delete: &'static str,
    tip_wallpaper: &'static str,
    tip_settings: &'static str,
    // opciones
    opt_title: &'static str,
    opt_assoc: &'static str,
    opt_unassoc: &'static str,
    opt_close: &'static str,
    opt_assoc_on: &'static str,
    opt_assoc_off: &'static str,
    opt_assoc_done: &'static str,
    opt_assoc_fail: &'static str,
}

const ES: Tr = Tr {
    status_open_hint: "Ctrl+O para abrir · arrastrá archivos a la ventana",
    st_no_images: "Sin imágenes en la carpeta",
    st_loading: "Cargando {} …",
    st_decode_error: "Error de decodificación",
    st_animated: "{} · animación de {} cuadros",
    st_deleted: "Movido a la Papelera: {}",
    st_folder_empty: "Carpeta vacía · Ctrl+O para abrir otra imagen",
    st_wallpaper_ok: "Fondo de pantalla aplicado",
    err_not_exists: "No existe: {}",
    err_unsupported: "Formato no soportado: {}",
    err_decode: "No se pudo decodificar {}",
    err_trash: "No se pudo mover a la Papelera: {e}",
    err_wallpaper: "No se pudo aplicar el fondo: {e}",
    dlg_open_title: "Abrir imagen",
    dlg_filter: "Imágenes",
    dlg_delete_title: "Mover a la Papelera",
    dlg_delete_q: "¿Mover {} a la Papelera de reciclaje?",
    dlg_wallpaper_title: "Fondo de pantalla",
    dlg_wallpaper_q: "¿Establecer {} como fondo de pantalla?",
    btn_move: "Mover",
    btn_apply: "Aplicar",
    btn_cancel: "Cancelar",
    dlg_hint: "← → o Tab: elegir   ·   Enter: confirmar   ·   Esc: cancelar",
    tip_open: "Abrir imagen (Ctrl+O)",
    tip_zoom_out: "Alejar (rueda abajo)",
    tip_zoom_in: "Acercar (rueda arriba)",
    tip_fit: "Ajustar a ventana · doble clic en la foto",
    tip_prev: "Anterior (←)",
    tip_next: "Siguiente (→)",
    tip_pause: "Pausar (Espacio)",
    tip_play: "Reproducir (Espacio)",
    tip_no_anim: "Sin animación",
    tip_rot_ccw: "Rotar 90° a la izquierda",
    tip_rot_cw: "Rotar 90° a la derecha",
    tip_delete: "Mover a la Papelera (Supr)",
    tip_wallpaper: "Establecer como fondo de pantalla",
    tip_settings: "Opciones",
    opt_title: "Opciones",
    opt_assoc: "Asociar extensiones de imagen a RustyPics (requiere admin)",
    opt_unassoc: "Quitar asociación",
    opt_close: "Cerrar",
    opt_assoc_on: "Asociación aplicada. Reiniciá el Explorador si no surte efecto.",
    opt_assoc_off: "Asociación eliminada.",
    opt_assoc_done: "Listo",
    opt_assoc_fail: "Fallo (¿ejecutar como administrador?)",
};

const EN: Tr = Tr {
    status_open_hint: "Ctrl+O to open · drag files onto the window",
    st_no_images: "No images in folder",
    st_loading: "Loading {} …",
    st_decode_error: "Decode error",
    st_animated: "{} · {}-frame animation",
    st_deleted: "Moved to Recycle Bin: {}",
    st_folder_empty: "Folder empty · Ctrl+O to open another image",
    st_wallpaper_ok: "Wallpaper applied",
    err_not_exists: "Does not exist: {}",
    err_unsupported: "Unsupported format: {}",
    err_decode: "Could not decode {}",
    err_trash: "Could not move to Recycle Bin: {e}",
    err_wallpaper: "Could not apply wallpaper: {e}",
    dlg_open_title: "Open image",
    dlg_filter: "Images",
    dlg_delete_title: "Move to Recycle Bin",
    dlg_delete_q: "Move {} to the Recycle Bin?",
    dlg_wallpaper_title: "Wallpaper",
    dlg_wallpaper_q: "Set {} as wallpaper?",
    btn_move: "Move",
    btn_apply: "Apply",
    btn_cancel: "Cancel",
    dlg_hint: "← → or Tab: choose   ·   Enter: confirm   ·   Esc: cancel",
    tip_open: "Open image (Ctrl+O)",
    tip_zoom_out: "Zoom out (scroll down)",
    tip_zoom_in: "Zoom in (scroll up)",
    tip_fit: "Fit to window · double-click the photo",
    tip_prev: "Previous (←)",
    tip_next: "Next (→)",
    tip_pause: "Pause (Space)",
    tip_play: "Play (Space)",
    tip_no_anim: "No animation",
    tip_rot_ccw: "Rotate 90° left",
    tip_rot_cw: "Rotate 90° right",
    tip_delete: "Move to Recycle Bin (Del)",
    tip_wallpaper: "Set as wallpaper",
    tip_settings: "Options",
    opt_title: "Options",
    opt_assoc: "Associate image extensions with RustyPics (needs admin)",
    opt_unassoc: "Remove association",
    opt_close: "Close",
    opt_assoc_on: "Association applied. Restart Explorer if it doesn't take effect.",
    opt_assoc_off: "Association removed.",
    opt_assoc_done: "Done",
    opt_assoc_fail: "Failed (run as administrator?)",
};

// ---------------------------------------------------------------------------
// Paleta Dark Aero
// ---------------------------------------------------------------------------
const ACRYLIC: Color32 = rgba(15, 15, 18, 215);
const ACRYLIC_EDGE: Color32 = rgba(255, 255, 255, 38);
/// Lienzo central sólido #141414
const CANVAS: Color32 = Color32::from_rgb(0x14, 0x14, 0x14);
/// Alto de la barra inferior de controles
const BAR_HEIGHT: f32 = 74.0;

const SUPPORTED_EXTENSIONS: &[&str] = &[
    "png", "jpg", "jpeg", "gif", "webp", "bmp", "ico", "tif", "tiff", "heic", "heif",
];

fn is_supported(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| SUPPORTED_EXTENSIONS.contains(&e.to_ascii_lowercase().as_str()))
        .unwrap_or(false)
}

// ---------------------------------------------------------------------------
// Modelo de imagen cargada (frames RGBA + delays por cuadro)
// ---------------------------------------------------------------------------
struct LoadedImage {
    frames: Vec<ColorImage>,
    /// milisegundos por cuadro; para imágenes estáticas es [0]
    delays_ms: Vec<u64>,
}

impl LoadedImage {
    fn frame_count(&self) -> usize {
        self.frames.len()
    }

    fn is_animated(&self) -> bool {
        self.frames.len() > 1
    }

    fn delay_ms(&self, index: usize) -> u64 {
        self.delays_ms
            .get(index)
            .copied()
            .unwrap_or(100)
            .max(1)
    }
}

// ---------------------------------------------------------------------------
// Decodificación (corre en un hilo en segundo plano)
// ---------------------------------------------------------------------------

/// Detecta el formato real por firma de bytes, ignorando la extensión.
/// Varias wallpapers de Microsoft vienen como PNG con extensión .jpg.
enum Sniffed {
    Gif,
    Webp,
    Png,
    Jpeg,
    Heic,
    Unknown,
}

fn sniff_format(path: &Path) -> Sniffed {
    use std::io::Read;
    let mut head = [0u8; 12];
    let Ok(mut f) = std::fs::File::open(path) else {
        return Sniffed::Unknown;
    };
    if f.read_exact(&mut head).is_err() {
        return Sniffed::Unknown;
    }
    if head.starts_with(b"GIF87a") || head.starts_with(b"GIF89a") {
        return Sniffed::Gif;
    }
    if head.starts_with(b"RIFF") && head[8..12] == *b"WEBP" {
        return Sniffed::Webp;
    }
    if head.starts_with(&[0x89, b'P', b'N', b'G']) {
        return Sniffed::Png;
    }
    if head.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return Sniffed::Jpeg;
    }
    // ISO-BMFF (HEIC/HEIF/AVIF): "ftyp" en el offset 4.
    if head.len() >= 8 && &head[4..8] == b"ftyp" {
        return Sniffed::Heic;
    }
    Sniffed::Unknown
}

fn decode_file(path: &Path) -> Option<LoadedImage> {
    // Primero la firma real; si no se reconoce, se cae a la extensión.
    match sniff_format(path) {
        Sniffed::Gif => return decode_gif(path),
        Sniffed::Webp => return decode_webp(path),
        Sniffed::Png | Sniffed::Jpeg => return decode_static(path),
        Sniffed::Heic => return decode_heic(path),
        Sniffed::Unknown => {
            let ext = path
                .extension()
                .and_then(|e| e.to_str())
                .map(|e| e.to_ascii_lowercase())
                .unwrap_or_default();
            match ext.as_str() {
                "gif" => decode_gif(path),
                "webp" => decode_webp(path),
                "heic" | "heif" => decode_heic(path),
                _ => decode_static(path),
            }
        }
    }
}

/// GIF: usa AnimationDecoder para respetar el delay de cada cuadro.
fn decode_gif(path: &Path) -> Option<LoadedImage> {
    use image::{codecs::gif::GifDecoder, AnimationDecoder};

    let file = std::fs::File::open(path).ok()?;
    let decoder = GifDecoder::new(std::io::BufReader::new(file)).ok()?;
    let mut frames = Vec::new();
    let mut delays = Vec::new();
    for frame in decoder.into_frames() {
        let Ok(frame) = frame else { break };
        let rgba = frame.buffer().clone();
        // GIF delays vienen en centésimas de segundo (numer/denom en ms).
        let (num, den) = frame.delay().numer_denom_ms();
        let ms = if num == 0 {
            100 // GIFs sin delay explícito: 100 ms por cuadro
        } else {
            (num as u64 * 1000) / den.max(1) as u64
        };
        delays.push(ms.max(1));
        let (w, h) = rgba.dimensions();
        let raw = rgba.into_raw();
        frames.push(ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &raw));
        if frames.len() >= 4000 {
            break; // tope defensivo para GIFs gigantes
        }
    }
    if frames.is_empty() {
        return None;
    }
    Some(LoadedImage { frames, delays_ms: delays })
}

/// WebP: webp-animation para animados, image para estáticos.
fn decode_webp(path: &Path) -> Option<LoadedImage> {
    let data = std::fs::read(path).ok()?;

    // Intento como animación
    if let Ok(decoder) = webp_animation::Decoder::new(&data) {
        let mut frames = Vec::new();
        let mut delays = Vec::new();
        let mut prev_ts: i32 = 0;
        for frame in decoder {
            let (w, h) = frame.dimensions();
            let ts = frame.timestamp();
            let ms = if prev_ts == 0 && frames.is_empty() {
                100
            } else {
                (ts - prev_ts).max(0) as u64
            };
            prev_ts = ts;
            delays.push(ms.max(1));
            frames.push(ColorImage::from_rgba_unmultiplied(
                [w as usize, h as usize],
                frame.data(),
            ));
            if frames.len() >= 4000 {
                break;
            }
        }
        if frames.len() > 1 {
            return Some(LoadedImage { frames, delays_ms: delays });
        }
    }

    // Estático (o animación de un solo cuadro)
    let img = image::load_from_memory(&data).ok()?;
    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    let raw = rgba.into_raw();
    Some(LoadedImage {
        frames: vec![ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &raw)],
        delays_ms: vec![0],
    })
}

fn decode_static(path: &Path) -> Option<LoadedImage> {
    // load_from_memory en vez de image::open: open() elige el codec por
    // EXTENSION y revienta con archivos cuyo nombre miente (wallpapers de
    // Microsoft que son PNG con extensión .jpg). El sniff ya decidió la
    // ruta; acá lo único que importa son los bytes.
    let bytes = std::fs::read(path).ok()?;
    let img = image::load_from_memory(&bytes).ok()?;
    // EXIF Orientation: las fotos de celular se guardan "de costado" y el
    // codec no las gira. Se lee el tag 0x0112 del bloque TIFF (JPEG APP1 o
    // PNG eXIf) y se aplica la rotación/volteo correspondiente.
    let mut rgba = apply_exif_orientation(img.to_rgba8(), &bytes);
    let (w, h) = rgba.dimensions();
    let raw = std::mem::take(&mut rgba).into_raw();
    Some(LoadedImage {
        frames: vec![ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &raw)],
        delays_ms: vec![0],
    })
}

/// Lee el tag EXIF Orientation (0x0112) de un JPEG (segmento APP1) o de un
/// PNG (chunk eXIf). Devuelve None si no hay EXIF o si el bloque no es un
/// TIFF válido. Parser mínimo, sin deps.
fn exif_orientation(bytes: &[u8]) -> Option<u16> {
    let tiff = if bytes.starts_with(&[0xFF, 0xD8]) {
        jpeg_exif_tiff(bytes)?
    } else if bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
        png_exif_tiff(bytes)?
    } else {
        return None;
    };
    tiff_orientation(tiff)
}

/// Busca el segmento APP1 con "Exif\0\0" en un JPEG y devuelve el TIFF.
fn jpeg_exif_tiff(bytes: &[u8]) -> Option<&[u8]> {
    let mut i = 2usize; // después de SOI (FF D8)
    while i + 4 <= bytes.len() {
        if bytes[i] != 0xFF {
            return None;
        }
        let marker = bytes[i + 1];
        if marker == 0xD8 || marker == 0xDA || marker == 0x01 || (0xD0..=0xD9).contains(&marker) {
            return None; // SOS o marcador sin longitud: no hay más metadata
        }
        let len = u16::from_be_bytes([bytes[i + 2], bytes[i + 3]]) as usize;
        if len < 2 || i + 2 + len > bytes.len() {
            return None;
        }
        let seg = &bytes[i + 4..i + 2 + len];
        if marker == 0xE1 && seg.starts_with(b"Exif\0\0") {
            return Some(&seg[6..]);
        }
        i += 2 + len;
    }
    None
}

/// Busca el chunk eXIf en un PNG y devuelve el TIFF crudo.
fn png_exif_tiff(bytes: &[u8]) -> Option<&[u8]> {
    let mut i = 8usize; // después de la firma PNG
    while i + 8 <= bytes.len() {
        let len = u32::from_be_bytes([bytes[i], bytes[i + 1], bytes[i + 2], bytes[i + 3]]) as usize;
        let typ = &bytes[i + 4..i + 8];
        if typ == b"eXIf" {
            return bytes.get(i + 8..i + 8 + len);
        }
        i += 8 + len + 4; // longitud + tipo + datos + CRC
    }
    None
}

/// Lee la orientación del bloque TIFF (IFD0), tag 0x0112 tipo SHORT.
fn tiff_orientation(tiff: &[u8]) -> Option<u16> {
    let le = match tiff.get(..2) {
        Some(b"II") => true,
        Some(b"MM") => false,
        _ => return None,
    };
    let u16_at = |off: usize| -> Option<u16> {
        let b = tiff.get(off..off + 2)?;
        Some(if le {
            u16::from_le_bytes([b[0], b[1]])
        } else {
            u16::from_be_bytes([b[0], b[1]])
        })
    };
    let u32_at = |off: usize| -> Option<u32> {
        let b = tiff.get(off..off + 4)?;
        Some(if le {
            u32::from_le_bytes([b[0], b[1], b[2], b[3]])
        } else {
            u32::from_be_bytes([b[0], b[1], b[2], b[3]])
        })
    };
    if u16_at(2)? != 42 {
        return None;
    }
    let ifd_off = u32_at(4)? as usize;
    let count = u16_at(ifd_off)? as usize;
    for n in 0..count {
        let e = ifd_off + 2 + n * 12;
        if u16_at(e)? == 0x0112 {
            // SHORT de 1 valor: el valor vive en los primeros 2 bytes del
            // campo de valor (en little-endian y big-endian el campo de 4
            // bytes está alineado a la izquierda en BE).
            return u16_at(e + 8);
        }
    }
    None
}

fn apply_exif_orientation(mut rgba: image::RgbaImage, bytes: &[u8]) -> image::RgbaImage {
    use image::imageops;
    match exif_orientation(bytes) {
        Some(2) => imageops::flip_horizontal(&rgba),
        Some(3) => imageops::rotate180(&rgba),
        Some(4) => imageops::flip_vertical(&rgba),
        Some(5) => imageops::flip_horizontal(&imageops::rotate90(&rgba)),
        Some(6) => imageops::rotate90(&rgba),
        Some(7) => imageops::flip_horizontal(&imageops::rotate270(&rgba)),
        Some(8) => imageops::rotate270(&rgba),
        _ => rgba,
    }
}

/// HEIC/HEIF vía WIC de Windows: `image` no tiene codec HEIF. Solo se
/// intenta para firmas ISO-BMFF (ftyp) o extensiones .heic/.heif. Si la
/// HEIF Image Extension de Microsoft no está instalada, WIC falla y se
/// devuelve None (error de decodificación normal).
fn decode_heic(path: &Path) -> Option<LoadedImage> {
    #[cfg(windows)]
    {
        let (w, h, rgba) = wic::decode_heic_wic(path)?;
        Some(LoadedImage {
            frames: vec![ColorImage::from_rgba_unmultiplied(
                [w as usize, h as usize],
                &rgba,
            )],
            delays_ms: vec![0],
        })
    }
    #[cfg(not(windows))]
    {
        let _ = path;
        None
    }
}

/// Lista las imágenes compatibles de la carpeta, ordenadas por nombre.
fn list_folder_images(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_file() && is_supported(&p) {
                out.push(p);
            }
        }
    }
    out.sort_by(|a, b| {
        a.file_name()
            .unwrap_or_default()
            .cmp(b.file_name().unwrap_or_default())
    });
    out
}

enum LoadMsg {
    Done(PathBuf, Option<LoadedImage>),
    /// Lista de la carpeta, computada en un hilo (puede tardar en
    /// directorios con decenas de miles de archivos).
    FolderListed(PathBuf, Vec<PathBuf>),
}

// ---------------------------------------------------------------------------
// Estado de la aplicación
// ---------------------------------------------------------------------------
struct Viewer {
    // Colección
    files: Vec<PathBuf>,
    index: usize,

    // Imagen actual
    image: Option<LoadedImage>,
    texture: Option<TextureHandle>,
    texture_frame: usize, // frame subido a la textura (para saber si cambiar)
    loading: bool,

    // Canal de carga en segundo plano
    tx: Sender<LoadMsg>,
    rx: Receiver<LoadMsg>,

    // Animación
    anim_frame: usize,
    playing: bool,
    anim_start: Instant,

    // Vista
    zoom: f32, // 0.0 = ajustar a ventana
    pan: Vec2,
    rotation_steps: i32,

    // Estado UI
    status: String,
    load_error: Option<String>,
    delete_confirm: Option<PathBuf>,
    wallpaper_confirm: Option<PathBuf>,
    /// Qué botón del diálogo tiene el resaltado de teclado (true = primer botón).
    dialog_sel: bool,
    drop_hover: bool,
    /// Idioma detectado del host (es → Español, resto → inglés).
    lang: Lang,
    /// Panel de opciones abierto (engranaje).
    show_options: bool,
    /// Resultado del último intento de asociación de archivos.
    assoc_result: Option<String>,
}

impl Viewer {
    fn new(cc: &eframe::CreationContext<'_>, initial: Option<PathBuf>) -> Self {
        install_icons(&cc.egui_ctx);

        let (tx, rx) = mpsc::channel();
        let mut viewer = Self {
            files: Vec::new(),
            index: 0,
            image: None,
            texture: None,
            texture_frame: usize::MAX,
            loading: false,
            tx,
            rx,
            anim_frame: 0,
            playing: true,
            anim_start: Instant::now(),
            zoom: 0.0, // arranca ajustado a ventana
            pan: Vec2::ZERO,
            rotation_steps: 0,
            status: String::from("Ctrl+O para abrir · arrastrá archivos a la ventana"),
            load_error: None,
            delete_confirm: None,
            wallpaper_confirm: None,
            dialog_sel: true,
            drop_hover: false,
            lang: Lang::from_host(),
            show_options: false,
            assoc_result: None,
        };
        if let Some(path) = initial {
            viewer.open_path(&path);
        }
        viewer
    }

    fn open_path(&mut self, path: &Path) {
        let path = path.to_path_buf();
        if !path.is_file() {
            self.load_error = Some(self.tr().err_not_exists.replace("{}", &path.display().to_string()));
            return;
        }
        if !is_supported(&path) {
            self.load_error = Some(self.tr().err_unsupported.replace(
                "{}",
                &path.file_name().unwrap_or_default().to_string_lossy(),
            ));
            return;
        }
        // La primera imagen se decodifica YA (no se espera al listado).
        // El escaneo de la carpeta corre en un hilo y su resultado llega por
        // el canal: en directorios con 30.000+ archivos la UI no se cuelga y
        // el contador se completa cuando la lista está.
        self.files = vec![path.clone()];
        self.index = 0;
        if let Some(dir) = path.parent().map(|d| d.to_path_buf()) {
            let tx = self.tx.clone();
            let target = path.clone();
            std::thread::spawn(move || {
                let list = list_folder_images(&dir);
                let _ = tx.send(LoadMsg::FolderListed(target, list));
            });
        }
        self.load_current();
    }

    /// Aplica la lista de carpeta cuando llega del hilo de fondo. Solo si
    /// el estado sigue siendo "una sola imagen" (la que se abrió): si el
    /// usuario abrió otra carpeta, la respuesta vieja se descarta.
    fn apply_folder_list(&mut self, target: PathBuf, list: Vec<PathBuf>) {
        if self.files.len() != 1 || self.files.first() != Some(&target) {
            return;
        }
        if let Some(pos) = list.iter().position(|p| p == &target) {
            self.files = list;
            self.index = pos;
        } else {
            self.files = vec![target];
            self.index = 0;
        }
    }

    /// Lanza la decodificación en un hilo; libera la textura vieja YA.
    fn load_current(&mut self) {
        let Some(path) = self.files.get(self.index).cloned() else {
            self.image = None;
            self.texture = None;
            self.status = self.tr().st_no_images.to_owned();
            return;
        };
        // Liberar la textura anterior antes de decodificar: RAM mínima.
        self.texture = None;
        self.texture_frame = usize::MAX;
        self.image = None;
        self.anim_frame = 0;
        self.loading = true;
        self.load_error = None;
        self.status = self
            .tr()
            .st_loading
            .replace("{}", &path.file_name().unwrap_or_default().to_string_lossy());

        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let img = decode_file(&path);
            let _ = tx.send(LoadMsg::Done(path, img));
        });
    }

    fn apply_loaded(&mut self, path: PathBuf, img: Option<LoadedImage>) {
        // Si la foto que volvió ya no es la pedida (navegación rápida), se
        // descarta para no pisar la imagen nueva.
        if self.files.get(self.index) != Some(&path) {
            return;
        }
        self.loading = false;
        match img {
            Some(img) => {
                let name = path
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string();
                if img.is_animated() {
                    self.status = self.tr().st_animated.replace("{}", &name).replacen("{}", &img.frame_count().to_string(), 1);
                } else {
                    let f = &img.frames[0];
                    self.status = format!("{name} · {}×{}", f.size[0], f.size[1]);
                }
                self.anim_frame = 0;
                self.anim_start = Instant::now();
                self.playing = true;
                self.texture = None;
                self.texture_frame = usize::MAX;
                self.image = Some(img);
            }
            None => {
                self.load_error = Some(self.tr().err_decode.replace(
                    "{}",
                    &path.file_name().unwrap_or_default().to_string_lossy(),
                ));
                self.status = self.tr().st_decode_error.to_owned();
            }
        }
    }

    fn goto(&mut self, delta: isize) {
        if self.files.is_empty() {
            return;
        }
        let n = self.files.len() as isize;
        self.index = ((self.index as isize + delta).rem_euclid(n)) as usize;
        self.load_current();
    }

    fn request_delete(&mut self) {
        if let Some(path) = self.files.get(self.index).cloned() {
            self.delete_confirm = Some(path);
        }
    }

    fn request_wallpaper(&mut self) {
        if let Some(path) = self.files.get(self.index).cloned() {
            self.wallpaper_confirm = Some(path);
        }
    }

    /// Traducciones del idioma activo.
    fn tr(&self) -> Tr {
        match self.lang {
            Lang::Es => ES,
            Lang::En => EN,
        }
    }

    fn do_delete(&mut self) {
        let Some(path) = self.delete_confirm.take() else { return };
        match trash::delete(&path) {
            Ok(()) => {
                self.status = self.tr().st_deleted.replace(
                    "{}",
                    &path.file_name().unwrap_or_default().to_string_lossy(),
                );
                self.files.retain(|p| p != &path);
                if self.files.is_empty() {
                    self.image = None;
                    self.texture = None;
                    self.index = 0;
                    self.status = self.tr().st_folder_empty.to_owned();
                } else {
                    if self.index >= self.files.len() {
                        self.index = 0;
                    }
                    self.load_current();
                }
            }
            Err(e) => {
                self.load_error = Some(self.tr().err_trash.replace("{e}", &e.to_string()));
            }
        }
    }

    fn open_dialog(&mut self) {
        let tr = self.tr();
        if let Some(path) = rfd::FileDialog::new()
            .set_title(tr.dlg_open_title)
            .add_filter(tr.dlg_filter, &["png", "jpg", "jpeg", "gif", "webp", "bmp", "ico", "tif", "tiff", "heic", "heif"])
            .pick_file()
        {
            self.open_path(&path);
        }
    }

    /// Zoom efectivo cuando zoom=0 significa "ajustar a ventana".
    fn effective_zoom(&self, canvas: Rect) -> f32 {
        if self.zoom > 0.0 {
            return self.zoom;
        }
        let Some(img) = &self.image else { return 1.0 };
        let f = &img.frames[self.anim_frame.min(img.frames.len() - 1)];
        let (w, h) = (f.size[0] as f32, f.size[1] as f32);
        if w <= 0.0 || h <= 0.0 {
            return 1.0;
        }
        let avail = canvas.size() - Vec2::splat(20.0);
        (avail.x / w).min(avail.y / h).min(40.0).max(0.01)
    }

    /// Asocia las extensiones de imagen con el ejecutable actual (HKCR).
    fn associate_extensions(&mut self) {
        let exe = match std::env::current_exe() {
            Ok(p) => p,
            Err(_) => {
                self.assoc_result = Some(self.tr().opt_assoc_fail.to_owned());
                return;
            }
        };
        let exe_str = exe.to_string_lossy().replace('"', "");
        let cmd = format!("\"{exe_str}\" \"%1\"");
        let mut ok_all = true;
        for ext in SUPPORTED_EXTENSIONS {
            ok_all &= reg_associate(ext, &cmd);
        }
        self.assoc_result = Some(if ok_all {
            self.tr().opt_assoc_on.to_owned()
        } else {
            self.tr().opt_assoc_fail.to_owned()
        });
    }

    /// Quita la asociación (borra las claves ProgID creadas).
    fn unassociate_extensions(&mut self) {
        let mut ok_all = true;
        for ext in SUPPORTED_EXTENSIONS {
            ok_all &= reg_unassociate(ext);
        }
        self.assoc_result = Some(if ok_all {
            self.tr().opt_assoc_off.to_owned()
        } else {
            self.tr().opt_assoc_fail.to_owned()
        });
    }
}

// ---------------------------------------------------------------------------
// HEIC vía WIC de Windows (FFI manual con extern "system", sin deps).
// Decodifica el primer frame a RGBA8 cuando está instalada la HEIF Image
// Extension de Microsoft. Layout de vtable verificado contra
// windows-0.62.2 (Graphics/Imaging/mod.rs):
//   IUnknown:            0 QueryInterface, 1 AddRef, 2 Release
//   IWICImagingFactory:  3 CreateDecoderFromFilename, 10 CreateFormatConverter
//   IWICBitmapDecoder:   12 GetFrameCount, 13 GetFrame
//   IWICBitmapSource:    3 GetSize, 4 GetPixelFormat, 5 GetResolution,
//                        6 CopyPalette, 7 CopyPixels
//   IWICFormatConverter: 8 Initialize, 9 CanConvert
// ---------------------------------------------------------------------------
#[cfg(windows)]
mod wic {
    use std::ffi::c_void;
    use std::path::Path;

    type HRESULT = i32;

    #[repr(C)]
    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    struct Guid {
        data1: u32,
        data2: u16,
        data3: u16,
        data4: [u8; 8],
    }
    impl Guid {
        const fn from_u128(v: u128) -> Self {
            Guid {
                data1: (v >> 96) as u32,
                data2: ((v >> 80) & 0xffff) as u16,
                data3: ((v >> 64) & 0xffff) as u16,
                data4: [
                    ((v >> 56) & 0xff) as u8,
                    ((v >> 48) & 0xff) as u8,
                    ((v >> 40) & 0xff) as u8,
                    ((v >> 32) & 0xff) as u8,
                    ((v >> 24) & 0xff) as u8,
                    ((v >> 16) & 0xff) as u8,
                    ((v >> 8) & 0xff) as u8,
                    (v & 0xff) as u8,
                ],
            }
        }
    }

    const CLSID_WICIMAGINGFACTORY: Guid = Guid::from_u128(0xcacaf262_9370_4615_a13b_9f5539da4c0a);
    const IID_IWICIMAGINGFACTORY: Guid = Guid::from_u128(0xec5ec8a9_c395_4314_9c77_54d7a935ff70);
    // IID_IWICBITMAPFRAMEDECODE = 0x3b16811b_6a43_4ec9_a813_3d930c13b940
    // IID_IWICFORMATCONVERTER  = 0x00000301_a8f2_4877_ba0a_fd2b6645fb94
    // (solo documentación: GetFrame y CreateFormatConverter ya devuelven
    // la interfaz correcta, sin QueryInterface extra.)
    const GUID_WICPFORMAT32BPPBGRA: Guid = Guid::from_u128(0x6fddc324_4e03_4bfe_b185_3d77768dc90f);
    const COINIT_APARTMENTTHREADED: u32 = 0x0;
    const CLSCTX_INPROC_SERVER: u32 = 0x1;
    const GENERIC_READ: u32 = 0x8000_0000;
    const WICDECODEMETADATACACHE_ONDEMAND: i32 = 0;
    const WICBITMAPDITHER_TYPE_NONE: i32 = 0;
    const WICBITMAPPALETTE_TYPE_CUSTOM: i32 = 0;

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct WicRect {
        x: i32,
        y: i32,
        width: i32,
        height: i32,
    }

    #[link(name = "ole32")]
    unsafe extern "system" {
        fn CoInitializeEx(pvreserved: *mut c_void, dwcoinit: u32) -> HRESULT;
        fn CoCreateInstance(
            rclsid: *const Guid,
            punkouter: *mut c_void,
            dwclscontext: u32,
            riid: *const Guid,
            ppv: *mut *mut c_void,
        ) -> HRESULT;
    }

    struct Com {
        ptr: *mut c_void,
    }
    impl Com {
        fn new(ptr: *mut c_void) -> Self {
            Com { ptr }
        }
        fn is_null(&self) -> bool {
            self.ptr.is_null()
        }
        fn as_ptr(&self) -> *mut c_void {
            self.ptr
        }
    }
    impl Drop for Com {
        fn drop(&mut self) {
            if !self.is_null() {
                unsafe {
                    let vtable = *self.ptr.cast::<*const *const ()>();
                    let release = *vtable.add(2);
                    let release: unsafe extern "system" fn(*mut c_void) -> HRESULT =
                        std::mem::transmute(release);
                    let _ = release(self.ptr);
                }
            }
        }
    }

    unsafe fn vfn<T>(ptr: *mut c_void, idx: usize) -> T {
        let vtable = *ptr.cast::<*const *const ()>();
        let fp = *vtable.add(idx);
        std::mem::transmute_copy::<usize, T>(&(fp as usize))
    }

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    pub fn decode_heic_wic(path: &Path) -> Option<(u32, u32, Vec<u8>)> {
        unsafe { decode_inner(path) }
    }

    unsafe fn decode_inner(path: &Path) -> Option<(u32, u32, Vec<u8>)> {
        // Si el hilo ya tiene un apartamento COM (S_FALSE o
        // RPC_E_CHANGED_MODE), igual se sigue: el apartamento ya existe.
        let _ = CoInitializeEx(std::ptr::null_mut(), COINIT_APARTMENTTHREADED);

        let mut factory_ptr: *mut c_void = std::ptr::null_mut();
        if CoCreateInstance(
            &CLSID_WICIMAGINGFACTORY,
            std::ptr::null_mut(),
            CLSCTX_INPROC_SERVER,
            &IID_IWICIMAGINGFACTORY,
            &mut factory_ptr,
        ) != 0
            || factory_ptr.is_null()
        {
            return None;
        }
        let factory = Com::new(factory_ptr);

        let fname = wide(&path.to_string_lossy().into_owned());
        let mut decoder_ptr: *mut c_void = std::ptr::null_mut();
        let create_decoder: unsafe extern "system" fn(
            *mut c_void,
            *const u16,
            *const Guid,
            u32,
            i32,
            *mut *mut c_void,
        ) -> HRESULT = vfn(factory.as_ptr(), 3);
        if create_decoder(
            factory.as_ptr(),
            fname.as_ptr(),
            std::ptr::null(),
            GENERIC_READ,
            WICDECODEMETADATACACHE_ONDEMAND,
            &mut decoder_ptr,
        ) != 0
            || decoder_ptr.is_null()
        {
            return None;
        }
        let decoder = Com::new(decoder_ptr);

        let mut frame_ptr: *mut c_void = std::ptr::null_mut();
        let get_frame: unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> HRESULT =
            vfn(decoder.as_ptr(), 13);
        if get_frame(decoder.as_ptr(), 0, &mut frame_ptr) != 0 || frame_ptr.is_null() {
            return None;
        }
        let frame = Com::new(frame_ptr);

        let mut converter_ptr: *mut c_void = std::ptr::null_mut();
        let create_converter: unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> HRESULT =
            vfn(factory.as_ptr(), 10);
        if create_converter(factory.as_ptr(), &mut converter_ptr) != 0 || converter_ptr.is_null() {
            return None;
        }
        let converter = Com::new(converter_ptr);
        let init_converter: unsafe extern "system" fn(
            *mut c_void,
            *mut c_void,
            *const Guid,
            i32,
            *mut c_void,
            f64,
            i32,
        ) -> HRESULT = vfn(converter.as_ptr(), 8);
        if init_converter(
            converter.as_ptr(),
            frame.as_ptr(),
            &GUID_WICPFORMAT32BPPBGRA,
            WICBITMAPDITHER_TYPE_NONE,
            std::ptr::null_mut(),
            0.0,
            WICBITMAPPALETTE_TYPE_CUSTOM,
        ) != 0 {
            return None;
        }

        let mut w: u32 = 0;
        let mut h: u32 = 0;
        let get_size: unsafe extern "system" fn(*mut c_void, *mut u32, *mut u32) -> HRESULT =
            vfn(converter.as_ptr(), 3);
        if get_size(converter.as_ptr(), &mut w, &mut h) != 0 || w == 0 || h == 0 {
            return None;
        }
        let stride = w * 4;
        let mut bgra = vec![0u8; (stride * h) as usize];
        let copy_pixels: unsafe extern "system" fn(
            *mut c_void,
            *const WicRect,
            u32,
            u32,
            *mut u8,
        ) -> HRESULT = vfn(converter.as_ptr(), 7);
        if copy_pixels(
            converter.as_ptr(),
            std::ptr::null(),
            stride,
            stride * h,
            bgra.as_mut_ptr(),
        ) != 0 {
            return None;
        }

        let mut rgba = Vec::with_capacity(bgra.len());
        for px in bgra.chunks_exact(4) {
            rgba.push(px[2]);
            rgba.push(px[1]);
            rgba.push(px[0]);
            rgba.push(px[3]);
        }
        Some((w, h, rgba))
    }
}

// ---------------------------------------------------------------------------
// Íconos: se incrustan en memoria (include_bytes!) y se registran como
// recursos del contexto; los botones los piden por URI "visor://…".
// ---------------------------------------------------------------------------
fn install_icons(ctx: &Context) {
    ctx.include_bytes("visor://prev.svg", ICON_PREV);
    ctx.include_bytes("visor://next.svg", ICON_NEXT);
    ctx.include_bytes("visor://play.svg", ICON_PLAY);
    ctx.include_bytes("visor://pause.svg", ICON_PAUSE);
    ctx.include_bytes("visor://zoom_in.svg", ICON_ZOOM_IN);
    ctx.include_bytes("visor://zoom_out.svg", ICON_ZOOM_OUT);
    ctx.include_bytes("visor://fit.svg", ICON_FIT);
    ctx.include_bytes("visor://rotate_ccw.svg", ICON_ROTATE_CCW);
    ctx.include_bytes("visor://rotate_cw.svg", ICON_ROTATE_CW);
    ctx.include_bytes("visor://delete.svg", ICON_DELETE);
    ctx.include_bytes("visor://open.svg", ICON_OPEN);
    ctx.include_bytes("visor://wallpaper.svg", ICON_WALLPAPER);
    ctx.include_bytes("visor://settings.svg", ICON_SETTINGS);
    egui_extras::install_image_loaders(ctx);
}

/// Botón circular con ícono WLM. `uri` es un "visor://…" registrado.
fn icon_button(
    ui: &mut egui::Ui,
    uri: &'static str,
    size: f32,
    tooltip: &str,
    enabled: bool,
) -> egui::Response {
    let image = egui::Image::new(uri)
        .fit_to_exact_size(Vec2::splat(size))
        .tint(if enabled { Color32::WHITE } else { Color32::from_gray(96) });
    let button = egui::Button::image(image)
        .frame(false)
        .min_size(Vec2::splat(size + 6.0));
    let response = ui.add_sized(Vec2::splat(size + 10.0), button);
    if enabled {
        response.on_hover_text(tooltip)
    } else {
        response
    }
}

// ---------------------------------------------------------------------------
// Asociación de archivos (HKCR vía winreg-style FFI con advapi32, sin deps)
// ProgID: RustyPics.<ext>  →  shell\open\command = "<exe>" "%1"
// ---------------------------------------------------------------------------
#[cfg(windows)]
mod registry {
    use std::ffi::c_void;
    use std::os::windows::ffi::OsStrExt;

    const KEY_WRITE: u32 = 0x20006; // KEY_ALL_ACCESS simplificado para crear
    const HKEY_CLASSES_ROOT: *mut c_void = -2147483648i32 as *mut c_void; // 0x80000000

    unsafe fn wide(s: &str) -> Vec<u16> {
        std::ffi::OsStr::new(s)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect()
    }

    #[link(name = "advapi32")]
    unsafe extern "system" {
        fn RegOpenKeyExW(
            hKey: *mut c_void,
            lpSubKey: *const u16,
            ulOptions: u32,
            samDesired: u32,
            phkResult: *mut *mut c_void,
        ) -> i32;
        fn RegCreateKeyExW(
            hKey: *mut c_void,
            lpSubKey: *const u16,
            Reserved: u32,
            lpClass: *mut u16,
            dwOptions: u32,
            samDesired: u32,
            lpSecurityDescriptor: *mut c_void,
            phkResult: *mut *mut c_void,
            lpdwDisposition: *mut u32,
        ) -> i32;
        fn RegSetValueExW(
            hKey: *mut c_void,
            lpValueName: *const u16,
            Reserved: u32,
            dwType: u32,
            lpData: *const u8,
            cbData: u32,
        ) -> i32;
        fn RegDeleteTreeW(hKey: *mut c_void, lpSubKey: *const u16) -> i32;
        fn RegDeleteValueW(hKey: *mut c_void, lpValueName: *const u16) -> i32;
        fn RegCloseKey(hKey: *mut c_void) -> i32;
    }

    const REG_SZ: u32 = 1;

    fn set_str(root: *mut c_void, sub: &str, name: &str, value: &str) -> bool {
        unsafe {
            let mut h: *mut c_void = std::ptr::null_mut();
            let sub_w = wide(sub);
            let r = RegCreateKeyExW(
                root, sub_w.as_ptr(), 0, std::ptr::null_mut(), 0, KEY_WRITE,
                std::ptr::null_mut(), &mut h, std::ptr::null_mut(),
            );
            if r != 0 || h.is_null() {
                return false;
            }
            let name_w = wide(name);
            let val_w = wide(value);
            let bytes: Vec<u8> = val_w.iter().flat_map(|u| u.to_ne_bytes()).collect();
            let ok = RegSetValueExW(
                h, name_w.as_ptr(), 0, REG_SZ, bytes.as_ptr(),
                (bytes.len().max(2)) as u32,
            ) == 0;
            RegCloseKey(h);
            ok
        }
    }

    /// Crea RustyPics.<ext> y su comando de apertura.
    pub fn associate(ext: &str, cmd: &str) -> bool {
        let progid = format!("RustyPics.{}", ext.to_ascii_lowercase());
        let ok = set_str(
            HKEY_CLASSES_ROOT,
            &progid,
            "",
            &format!("RustyPics image (.{})", ext),
        );
        // DefaultIcon: subclave con el valor por defecto (no un valor
        // nombrado "DefaultIcon" en la ProgID). Sin esto, Explorer muestra
        // el ícono genérico de exe en el diálogo "Abrir con".
        let exe = std::env::current_exe()
            .ok()
            .map(|p| p.to_string_lossy().replace('"', ""));
        let ok_icon = match &exe {
            Some(path) => set_str(
                HKEY_CLASSES_ROOT,
                &format!(r"{progid}\DefaultIcon"),
                "",
                &format!("{path},0"),
            ),
            None => false,
        };
        // FriendlyAppName: lo que el diálogo "Abrir con" muestra en vez de
        // "rustypics.exe" (HKCR\Applications\<exe>\FriendlyAppName).
        let ok_app = match &exe {
            Some(path) => {
                let fname = std::path::Path::new(path)
                    .file_name()
                    .map(|f| f.to_string_lossy().into_owned())
                    .unwrap_or_else(|| "rustypics.exe".to_owned());
                set_str(
                    HKEY_CLASSES_ROOT,
                    &format!(r"Applications\{fname}\FriendlyAppName"),
                    "",
                    "RustyPics",
                )
            }
            None => false,
        };
        let ok2 = set_str(HKEY_CLASSES_ROOT, &format!(r"{progid}\shell\open\command"), "", cmd);
        // ext → ProgID (en HKCR\.<ext>, para no tocar la rama de usuario)
        let ok3 = set_str(HKEY_CLASSES_ROOT, &format!(".{}", ext), "", &progid);
        ok && ok_icon && ok_app && ok2 && ok3
    }

    /// Borra la ProgID y la entrada de la extensión (solo el valor
    /// por defecto de .<ext>, no la clave entera: esa tiene Content Type,
    /// PerceivedType y OpenWithProgids del sistema).
    pub fn unassociate(ext: &str) -> bool {
        let progid = format!("RustyPics.{}", ext.to_ascii_lowercase());
        unsafe {
            let p = wide(&progid);
            let r1 = RegDeleteTreeW(HKEY_CLASSES_ROOT, p.as_ptr());
            // solo el valor por defecto de .<ext>
            let mut h: *mut c_void = std::ptr::null_mut();
            let e = wide(&format!(".{}", ext));
            let opened = RegOpenKeyExW(HKEY_CLASSES_ROOT, e.as_ptr(), 0, 0x20006, &mut h);
            let r2 = if opened == 0 && !h.is_null() {
                let ok = RegDeleteValueW(h, std::ptr::null());
                RegCloseKey(h);
                ok
            } else {
                0
            };
            // ERROR_FILE_NOT_EXISTS (2) cuenta como "ya no existe": éxito
            (r1 == 0 || r1 == 2) && (r2 == 0 || r2 == 2)
        }
    }
}

#[cfg(windows)]
fn reg_associate(ext: &str, cmd: &str) -> bool {
    registry::associate(ext, cmd)
}

#[cfg(windows)]
fn reg_unassociate(ext: &str) -> bool {
    registry::unassociate(ext)
}

#[cfg(not(windows))]
fn reg_associate(_ext: &str, _cmd: &str) -> bool {
    false
}

#[cfg(not(windows))]
fn reg_unassociate(_ext: &str) -> bool {
    false
}

// ---------------------------------------------------------------------------
// Fondo de escritorio (Win32 SystemParametersInfoW, sin dependencias extra)
// ---------------------------------------------------------------------------
// IMPORTANTE: la versión W (UTF-16), no la A. Con la A, las rutas con
// acentos/ñ ("Captura de pantalla (3).png") se corrompen, Windows no
// encuentra el archivo y deja el escritorio en negro.
#[cfg(windows)]
#[link(name = "user32")]
unsafe extern "system" {
    fn SystemParametersInfoW(
        uiAction: u32,
        uiParam: u32,
        pvParam: *mut std::ffi::c_void,
        fWinIni: u32,
    ) -> i32;
}

#[cfg(windows)]
fn set_wallpaper(path: &std::path::Path) -> Result<(), String> {
    // SPI_SETDESKWALLPAPER = 0x0014; SPIF_UPDATEINIFILE | SPIF_SENDCHANGE = 0x03
    // La ruta debe existir y ser absoluta; si no, Windows pinta negro.
    if !path.is_file() {
        return Err(format!("no existe el archivo: {}", path.display()));
    }
    let mut utf16: Vec<u16> = path.to_string_lossy().encode_utf16().collect();
    utf16.push(0);
    let ok = unsafe {
        SystemParametersInfoW(0x0014, 0, utf16.as_mut_ptr().cast::<std::ffi::c_void>(), 0x03)
    };
    if ok != 0 {
        Ok(())
    } else {
        Err(format!("SystemParametersInfoW falló (err {})", std::io::Error::last_os_error()))
    }
}

// ---------------------------------------------------------------------------
// eframe::App
// ---------------------------------------------------------------------------
impl eframe::App for Viewer {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        // Ventana transparente: el escritorio se ve a través del acrílico.
        [0.0, 0.0, 0.0, 0.0]
    }

    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        // ----- mensajes del hilo de carga -----
        while let Ok(msg) = self.rx.try_recv() {
            match msg {
                LoadMsg::Done(path, img) => self.apply_loaded(path, img),
                LoadMsg::FolderListed(target, list) => self.apply_folder_list(target, list),
            }
        }

        // ----- atajos de teclado -----
        // Con un diálogo abierto el teclado le pertenece a él (Enter confirma,
        // flechas/Tab mueven el foco), así que los atajos globales se pausan.
        let dialog_open = self.delete_confirm.is_some() || self.wallpaper_confirm.is_some();
        let mut nav: isize = 0;
        let mut want_open = false;
        let mut want_delete = false;
        let mut want_toggle = false;
        ctx.input(|i| {
            if dialog_open {
                return;
            }
            if i.key_pressed(Key::O) && i.modifiers.command {
                want_open = true;
            }
            if i.key_pressed(Key::ArrowLeft) {
                nav -= 1;
            }
            if i.key_pressed(Key::ArrowRight) {
                nav += 1;
            }
            if i.key_pressed(Key::Delete) {
                want_delete = true;
            }
            if i.key_pressed(Key::Space) {
                want_toggle = true;
            }
            if i.key_pressed(Key::Escape) {
                self.zoom = 0.0;
                self.pan = Vec2::ZERO;
            }
            if i.key_pressed(Key::Equals) || i.key_pressed(Key::Plus) {
                self.zoom = (self.effective_zoom(ctx.screen_rect()) * 1.25).min(40.0);
            }
            if i.key_pressed(Key::Minus) {
                self.zoom = (self.effective_zoom(ctx.screen_rect()) / 1.25).max(0.02);
            }
        });
        if want_open {
            self.open_dialog();
        }
        if nav != 0 {
            self.goto(nav);
        }
        if want_delete {
            self.request_delete();
        }
        if want_toggle && self.image.as_ref().map(|i| i.is_animated()).unwrap_or(false) {
            self.playing = !self.playing;
            self.anim_start = Instant::now();
        }

        // ----- drag & drop -----
        self.drop_hover = ctx.input(|i| !i.raw.hovered_files.is_empty());
        let dropped: Vec<PathBuf> = ctx
            .input(|i| {
                i.raw
                    .dropped_files
                    .iter()
                    .filter_map(|f| f.path.clone())
                    .collect()
            });
        if let Some(first) = dropped.first() {
            self.open_path(first);
        }

        // ----- animación: avanza el cuadro respetando el delay -----
        let animated = self
            .image
            .as_ref()
            .map(|i| i.is_animated())
            .unwrap_or(false);
        if self.playing && animated {
            if let Some(img) = &self.image {
                let delay = Duration::from_millis(img.delay_ms(self.anim_frame));
                if self.anim_start.elapsed() >= delay {
                    self.anim_frame = (self.anim_frame + 1) % img.frames.len();
                    self.anim_start = Instant::now();
                }
            }
        }

        // rect del lienzo, compartido: los botones de zoom lo necesitan antes
        // de que el CentralPanel exista (se rellena en el mismo frame)
        let canvas_rect_cell = std::cell::Cell::new(Rect::NOTHING);

        // ===== PANELES =====
        // IMPORTANTE: en egui los TopBottomPanel declarados ANTES del
        // CentralPanel le reservan espacio. Declararlos después hacía que el
        // lienzo ocupara toda la ventana y la barra se apilara ENCIMA, con el
        // acrílico tapando los íconos (esos "íconos oscurecidos").
        let screen = ctx.screen_rect();

        // ----- barra inferior: se declara PRIMERO para reservarse espacio -----
        egui::TopBottomPanel::bottom("controls")
            .exact_height(BAR_HEIGHT)
            .frame(
                Frame::new()
                    .fill(ACRYLIC)
                    .inner_margin(egui::Margin::same(0_i8)),
            )
            .show(ctx, |ui| {
                let panel_w = ui.available_width();
                let tr = self.tr();
                // Ancho real medido: 9 botones de 46 + prev/next de 52 +
                // play de 62 + espaciadores = 626. El centro del grupo queda
                // centrado; el engranaje y el contador van como overlays.
                let group_w: f32 = 626.0;
                let group_x = ((panel_w - group_w) * 0.5).max(4.0);
                // La fila se alinea al CENTRO vertical explícitamente: los
                // botones miden distinto (36/42/52 px) y sin esto egui
                // centraba cada uno en su propia caja, dejando a los chicos
                // "ms arriba" que el play grande.
                ui.horizontal_centered(|ui| {
                    ui.add_space(group_x);
                    let has_img = self.image.is_some();
                    let multi = self.files.len() > 1;

                    if icon_button(ui, "visor://open.svg", 36.0, tr.tip_open, true)
                        .clicked()
                    {
                        self.open_dialog();
                    }
                    ui.add_space(8.0);
                    if icon_button(
                        ui,
                        "visor://zoom_out.svg",
                        36.0,
                        tr.tip_zoom_out,
                        has_img,
                    )
                    .clicked()
                    {
                        self.zoom = (self.effective_zoom(canvas_rect_cell.get()) / 1.25).max(0.02);
                    }
                    ui.add_space(4.0);
                    if icon_button(ui, "visor://zoom_in.svg", 36.0, tr.tip_zoom_in, has_img)
                        .clicked()
                    {
                        self.zoom = (self.effective_zoom(canvas_rect_cell.get()) * 1.25).min(40.0);
                    }
                    ui.add_space(4.0);
                    if icon_button(
                        ui,
                        "visor://fit.svg",
                        36.0,
                        tr.tip_fit,
                        has_img,
                    )
                    .clicked()
                    {
                        self.zoom = 0.0;
                        self.pan = Vec2::ZERO;
                    }
                    ui.add_space(16.0);
                    if icon_button(ui, "visor://prev.svg", 42.0, tr.tip_prev, multi).clicked() {
                        self.goto(-1);
                    }
                    ui.add_space(10.0);
                    let play_uri = if self.playing && animated {
                        "visor://pause.svg"
                    } else {
                        "visor://play.svg"
                    };
                    let play_tip = if animated {
                        if self.playing {
                            tr.tip_pause
                        } else {
                            tr.tip_play
                        }
                    } else {
                        tr.tip_no_anim
                    };
                    if icon_button(ui, play_uri, 52.0, play_tip, animated).clicked() {
                        self.playing = !self.playing;
                        self.anim_start = Instant::now();
                    }
                    ui.add_space(10.0);
                    if icon_button(ui, "visor://next.svg", 42.0, tr.tip_next, multi).clicked() {
                        self.goto(1);
                    }
                    ui.add_space(16.0);
                    if icon_button(
                        ui,
                        "visor://rotate_ccw.svg",
                        36.0,
                        tr.tip_rot_ccw,
                        has_img,
                    )
                    .clicked()
                    {
                        self.rotation_steps -= 1;
                    }
                    ui.add_space(4.0);
                    if icon_button(
                        ui,
                        "visor://rotate_cw.svg",
                        36.0,
                        tr.tip_rot_cw,
                        has_img,
                    )
                    .clicked()
                    {
                        self.rotation_steps += 1;
                    }
                    ui.add_space(10.0);
                    if icon_button(
                        ui,
                        "visor://delete.svg",
                        36.0,
                        tr.tip_delete,
                        has_img,
                    )
                    .clicked()
                    {
                        self.request_delete();
                    }
                    ui.add_space(10.0);
                    if icon_button(
                        ui,
                        "visor://wallpaper.svg",
                        36.0,
                        tr.tip_wallpaper,
                        has_img,
                    )
                    .clicked()
                    {
                        self.request_wallpaper();
                    }
                    // El engranaje NO va en la fila centrada: se pinta como
                    // overlay al borde derecho (ver capa foreground).
                });
            });

        // ----- lienzo central: ahora SÍ reserva el espacio restante -----
        let canvas_rect = {
            egui::CentralPanel::default()
                .frame(Frame::new().fill(CANVAS))
                .show(ctx, |ui| {
                    let (response, painter) =
                        ui.allocate_painter(ui.available_size(), Sense::click_and_drag());
                    canvas_rect_cell.set(response.rect);
                    self.paint_canvas(&painter, response.rect, ui);
                    response.rect
                })
                .inner
        };

        // ----- capa decorativa: línea superior de la barra y contorno de drop,
        // pintadas en Background para que queden DEBAJO de todo lo demás -----
        let bottom = Rect::from_two_pos(
            Pos2::new(screen.min.x, screen.max.y - BAR_HEIGHT),
            screen.max,
        );
        let painter = ctx.layer_painter(LayerId {
            order: Order::Background,
            id: egui::Id::new("acrylic"),
        });
        painter.rect_filled(
            Rect::from_two_pos(bottom.min, Pos2::new(bottom.max.x, bottom.min.y + 1.0)),
            CornerRadius::ZERO,
            ACRYLIC_EDGE,
        );
        if self.drop_hover {
            let inner = Rect::from_center_size(screen.center(), screen.size() - Vec2::splat(3.0));
            painter.rect_stroke(
                inner,
                CornerRadius::ZERO,
                Stroke::new(2.0, rgba(120, 190, 255, 210)),
                egui::StrokeKind::Inside,
            );
        }

        // contador 1/45 como overlay en la capa foreground, SIEMPRE al
        // extremo derecho de la barra (fuera del flujo de los iconos)
        {
            let counter = if !self.files.is_empty() {
                format!("{} / {}", self.index + 1, self.files.len())
            } else {
                "—".to_owned()
            };
            let mut counter_text = counter;
            if let Some(img) = &self.image {
                if img.is_animated() {
                    counter_text = format!(
                        "{}  ·  cuadro {}/{}",
                        counter_text,
                        self.anim_frame + 1,
                        img.frames.len()
                    );
                }
            }
            let bar_cy = bottom.center().y;
            // Contador: al extremo derecho de la barra.
            ctx.layer_painter(LayerId {
                order: Order::Foreground,
                id: egui::Id::new("counter"),
            })
            .text(
                Pos2::new(bottom.max.x - 14.0, bar_cy),
                Align2::RIGHT_CENTER,
                counter_text,
                FontId::proportional(13.0),
                Color32::from_gray(185),
            );
        }

        // ----- engranaje de opciones: overlay al borde izquierdo de la barra -----
        // (el contador ocupa el derecho, así que el engranaje va simétrico
        // a la izquierda y deja el grupo de íconos centrado)
        {
            let bar_cy = bottom.center().y;
            let gear_rect = Rect::from_center_size(
                Pos2::new(bottom.min.x + 34.0, bar_cy),
                Vec2::splat(46.0),
            );
            let image = egui::Image::new("visor://settings.svg")
                .fit_to_exact_size(Vec2::splat(36.0))
                .tint(Color32::WHITE);
            let button = egui::Button::image(image)
                .frame(false)
                .min_size(Vec2::splat(46.0));
            let mut clicked = false;
            let mut hover = false;
            {
                let layer_id = LayerId {
                    order: Order::Middle,
                    id: egui::Id::new("gear_layer"),
                };
                let ui_builder = egui::UiBuilder::new()
                    .max_rect(gear_rect)
                    .layer_id(layer_id);
                let mut ui = egui::Ui::new(
                    ctx.clone(),
                    egui::Id::new("gear_overlay"),
                    ui_builder,
                );
                ui.allocate_new_ui(egui::UiBuilder::new(), |ui| {
                    let resp = ui.add(button);
                    hover = resp.hovered();
                    if resp.clicked() {
                        clicked = true;
                    }
                });
            }
            if clicked {
                self.show_options = !self.show_options;
                if self.show_options {
                    self.assoc_result = None;
                }
            }
            if hover {
                ctx.data_mut(|d| d.insert_temp(egui::Id::new("gear_tip"), self.tr().tip_settings));
            }
        }

        // Tooltip del engranaje (dibujado aparte, simple)
        if let Some(tip) = ctx.data(|d| d.get_temp::<String>(egui::Id::new("gear_tip"))) {
            ctx.layer_painter(LayerId {
                order: Order::Tooltip,
                id: egui::Id::new("gear_tip_paint"),
            })
            .text(
                Pos2::new(bottom.min.x + 34.0, bottom.min.y - 6.0),
                Align2::CENTER_BOTTOM,
                tip,
                FontId::proportional(12.0),
                Color32::from_gray(220),
            );
        }

        // ----- panel de opciones (engranaje) -----
        if self.show_options {
            let tr = self.tr();
            let mut close = false;
            let mut do_assoc = false;
            let mut do_unassoc = false;
            let area = egui::Window::new(tr.opt_title)
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, Vec2::new(0.0, 0.0))
                .default_width(380.0)
                .show(ctx, |ui| {
                    ui.label(RichText::new(tr.opt_title).strong());
                    ui.add_space(6.0);
                    ui.separator();
                    ui.add_space(6.0);
                    ui.label(tr.opt_assoc);
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui
                            .add(egui::Button::new(tr.btn_apply).fill(rgba(40, 110, 200, 200)))
                            .clicked()
                        {
                            do_assoc = true;
                        }
                        if ui
                            .add(egui::Button::new(tr.opt_unassoc).fill(rgba(150, 70, 40, 200)))
                            .clicked()
                        {
                            do_unassoc = true;
                        }
                    });
                    if let Some(res) = &self.assoc_result {
                        ui.add_space(6.0);
                        ui.label(RichText::new(res).color(Color32::from_gray(190)).size(11.5));
                    }
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui.button(tr.opt_close).clicked() {
                            close = true;
                        }
                    });
                });
            let _ = area;
            if do_assoc {
                self.associate_extensions();
            }
            if do_unassoc {
                self.unassociate_extensions();
            }
            if close || ctx.input(|i| i.key_pressed(Key::Escape)) {
                self.show_options = false;
            }
        }

        // ----- estado / errores sobre el lienzo -----
        let status_y = screen.max.y - BAR_HEIGHT - 10.0;
        let text_color = if self.load_error.is_some() {
            Color32::from_rgb(255, 130, 130)
        } else {
            Color32::from_gray(150)
        };
        let status_text = self
            .load_error
            .as_deref()
            .unwrap_or(self.status.as_str());
        ctx.layer_painter(LayerId {
            order: Order::Foreground,
            id: egui::Id::new("status"),
        })
        .text(
            Pos2::new(screen.min.x + 12.0, status_y),
            Align2::LEFT_BOTTOM,
            status_text,
            FontId::proportional(12.5),
            text_color,
        );

        // ----- confirmación de borrado -----
        // Navegación: ←/→ o Tab mueven el resaltado entre Mover/Cancelar,
        // Enter ejecuta el botón elegido, Escape cancela.
        if let Some(path) = self.delete_confirm.clone() {
            let tr = self.tr();
            let mut confirm = false;
            let mut cancel = false;
            if ctx.input(|i| i.key_pressed(Key::ArrowLeft) || i.key_pressed(Key::Tab)) {
                self.dialog_sel = !self.dialog_sel;
            }
            if ctx.input(|i| i.key_pressed(Key::ArrowRight)) {
                self.dialog_sel = !self.dialog_sel;
            }
            if ctx.input(|i| i.key_pressed(Key::Enter)) {
                if self.dialog_sel {
                    confirm = true;
                } else {
                    cancel = true;
                }
            }
            if ctx.input(|i| i.key_pressed(Key::Escape)) {
                cancel = true;
            }
            egui::Window::new(tr.dlg_delete_title)
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.label(RichText::new(tr.dlg_delete_q.replace(
                        "{}",
                        &path.file_name().unwrap_or_default().to_string_lossy(),
                    )));
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        let sel = self.dialog_sel;
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new(tr.btn_move)
                                        .color(if sel { Color32::WHITE } else { Color32::from_gray(200) })
                                        .strong(),
                                )
                                .fill(if sel { rgba(200, 60, 60, 200) } else { Color32::TRANSPARENT }),
                            )
                            .clicked()
                        {
                            confirm = true;
                        }
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new(tr.btn_cancel)
                                        .color(if !sel { Color32::WHITE } else { Color32::from_gray(200) })
                                        .strong(),
                                )
                                .fill(if !sel { rgba(90, 90, 100, 200) } else { Color32::TRANSPARENT }),
                            )
                            .clicked()
                        {
                            cancel = true;
                        }
                    });
                    ui.add_space(2.0);
                    ui.label(
                        RichText::new(tr.dlg_hint)
                            .color(Color32::from_gray(120))
                            .size(11.0),
                    );
                });
            if confirm {
                self.do_delete();
                self.dialog_sel = true;
            } else if cancel {
                self.delete_confirm = None;
            }
        }

        // ----- confirmación de fondo de pantalla (misma navegación) -----
        if let Some(path) = self.wallpaper_confirm.clone() {
            let tr = self.tr();
            let mut confirm = false;
            let mut cancel = false;
            if ctx.input(|i| i.key_pressed(Key::ArrowLeft) || i.key_pressed(Key::Tab)) {
                self.dialog_sel = !self.dialog_sel;
            }
            if ctx.input(|i| i.key_pressed(Key::ArrowRight)) {
                self.dialog_sel = !self.dialog_sel;
            }
            if ctx.input(|i| i.key_pressed(Key::Enter)) {
                if self.dialog_sel {
                    confirm = true;
                } else {
                    cancel = true;
                }
            }
            if ctx.input(|i| i.key_pressed(Key::Escape)) {
                cancel = true;
            }
            egui::Window::new(tr.dlg_wallpaper_title)
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.label(RichText::new(tr.dlg_wallpaper_q.replace(
                        "{}",
                        &path.file_name().unwrap_or_default().to_string_lossy(),
                    )));
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        let sel = self.dialog_sel;
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new(tr.btn_apply)
                                        .color(if sel { Color32::WHITE } else { Color32::from_gray(200) })
                                        .strong(),
                                )
                                .fill(if sel { rgba(40, 110, 200, 200) } else { Color32::TRANSPARENT }),
                            )
                            .clicked()
                        {
                            confirm = true;
                        }
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new(tr.btn_cancel)
                                        .color(if !sel { Color32::WHITE } else { Color32::from_gray(200) })
                                        .strong(),
                                )
                                .fill(if !sel { rgba(90, 90, 100, 200) } else { Color32::TRANSPARENT }),
                            )
                            .clicked()
                        {
                            cancel = true;
                        }
                    });
                    ui.add_space(2.0);
                    ui.label(
                        RichText::new(tr.dlg_hint)
                            .color(Color32::from_gray(120))
                            .size(11.0),
                    );
                });
            if confirm {
                match set_wallpaper(&path) {
                    Ok(()) => {
                        self.load_error = None;
                        self.status = self.tr().st_wallpaper_ok.to_owned();
                    }
                    Err(e) => {
                        self.load_error = Some(self.tr().err_wallpaper.replace("{e}", &e.to_string()))
                    }
                }
                self.wallpaper_confirm = None;
                self.dialog_sel = true;
            } else if cancel {
                self.wallpaper_confirm = None;
            }
        }

        // Repintar mientras haya animación, carga o drag.
        if animated && self.playing {
            let delay = self
                .image
                .as_ref()
                .map(|i| Duration::from_millis(i.delay_ms(self.anim_frame)))
                .unwrap_or(Duration::from_millis(100));
            let elapsed = self.anim_start.elapsed();
            if elapsed < delay {
                ctx.request_repaint_after(delay - elapsed);
            } else {
                ctx.request_repaint();
            }
        }
        if self.loading || self.drop_hover {
            ctx.request_repaint();
        }
    }
}

impl Viewer {
    /// Dibuja la imagen con zoom/pan/rotación, con clip al lienzo.
    fn paint_canvas(&mut self, painter: &Painter, canvas: Rect, ui: &egui::Ui) {
        painter.rect_filled(canvas, CornerRadius::ZERO, CANVAS);

        // --- entrada: rueda = zoom al cursor, arrastre = pan ---
        let scroll = ui.input(|i| i.raw_scroll_delta);
        let hover = ui.input(|i| i.pointer.hover_pos());
        if scroll.y != 0.0 {
            if let Some(cursor) = hover {
                if canvas.contains(cursor) && self.image.is_some() {
                    let factor = if scroll.y > 0.0 { 1.15 } else { 1.0 / 1.15 };
                    let current = self.effective_zoom(canvas);
                    let next = (current * factor).clamp(0.02, 40.0);
                    // el punto bajo el cursor queda fijo
                    let rel = (cursor - canvas.center() - self.pan) / current.max(0.0001);
                    self.pan = cursor - canvas.center() - rel * next;
                    self.zoom = next;
                }
            }
        }

        // arrastre = pan (clic izquierdo); doble clic = ajustar a ventana
        let drag_resp = ui.interact(canvas, ui.id().with("canvas_drag"), Sense::drag());
        if drag_resp.dragged() {
            self.pan += drag_resp.drag_delta();
        }
        if drag_resp.double_clicked() {
            self.zoom = 0.0;
            self.pan = Vec2::ZERO;
        }

        // --- sin imagen ---
        let Some(img) = &self.image else {
            if self.loading {
                painter.text(
                    canvas.center(),
                    Align2::CENTER_CENTER,
                    "Cargando…",
                    FontId::proportional(18.0),
                    Color32::from_gray(120),
                );
            } else if self.files.is_empty() {
                painter.text(
                    canvas.center(),
                    Align2::CENTER_CENTER,
                    "Ctrl+O para abrir una imagen\no arrastrá un archivo a la ventana",
                    FontId::proportional(16.0),
                    Color32::from_gray(110),
                );
            }
            return;
        };

        // --- frame actual ---
        let frame_idx = self.anim_frame.min(img.frames.len() - 1);
        let color_image = &img.frames[frame_idx];
        let (w, h) = (color_image.size[0] as f32, color_image.size[1] as f32);

        // --- textura: se crea/actualiza solo al cambiar de frame ---
        if self.texture.as_ref().map(|t| t.texture_frame_mismatch(color_image)).unwrap_or(true) {
            self.texture = Some(ui.ctx().load_texture(
                "visor_foto",
                color_image.clone(),
                TextureOptions::NEAREST,
            ));
            self.texture_frame = frame_idx;
        }
        let Some(texture) = &self.texture else { return };

        let zoom = self.effective_zoom(canvas);
        let angle = (self.rotation_steps as f32) * std::f32::consts::FRAC_PI_2;
        let (draw_w, draw_h) = if (self.rotation_steps % 2) != 0 {
            (h, w)
        } else {
            (w, h)
        };
        let half = Vec2::new(draw_w, draw_h) * zoom * 0.5;
        let center = canvas.center() + self.pan;

        // clip al lienzo para que la imagen ampliada no se desborde
        let clipped = painter.with_clip_rect(canvas);

        // mesh con rotación
        let ca = angle.cos();
        let sa = angle.sin();
        let corners = [
            Pos2::new(-half.x, -half.y),
            Pos2::new(half.x, -half.y),
            Pos2::new(half.x, half.y),
            Pos2::new(-half.x, half.y),
        ];
        let uvs = [
            Pos2::ZERO,
            Pos2::new(1.0, 0.0),
            Pos2::new(1.0, 1.0),
            Pos2::new(0.0, 1.0),
        ];
        let mut mesh = egui::Mesh::with_texture(texture.id());
        for (i, c) in corners.iter().enumerate() {
            let rotated = Pos2::new(
                center.x + c.x * ca - c.y * sa,
                center.y + c.x * sa + c.y * ca,
            );
            mesh.vertices.push(egui::epaint::Vertex {
                pos: rotated,
                uv: uvs[i],
                color: Color32::WHITE,
            });
        }
        mesh.indices.extend_from_slice(&[0, 1, 2, 0, 2, 3]);
        clipped.add(Shape::mesh(mesh));

        // --- textura de respaldo si la imagen no entró ---
        let _ = &self.texture_frame;
    }
}

// ---------------------------------------------------------------------------
// Ayuda: detección de mismatch de textura
// ---------------------------------------------------------------------------
trait TextureFrameCheck {
    fn texture_frame_mismatch(&self, image: &ColorImage) -> bool;
}
impl TextureFrameCheck for TextureHandle {
    fn texture_frame_mismatch(&self, image: &ColorImage) -> bool {
        let size = self.size();
        size[0] != image.size[0] || size[1] != image.size[1]
    }
}

// ---------------------------------------------------------------------------
// main
// ---------------------------------------------------------------------------
fn main() -> eframe::Result {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let initial: Option<PathBuf> = args
        .first()
        .map(PathBuf::from)
        .filter(|p| p.is_file());

    let viewport = egui::ViewportBuilder::default()
        .with_title("RustyPics")
        .with_inner_size([1100.0, 720.0])
        .with_min_inner_size([520.0, 380.0])
        .with_decorations(true)
        .with_transparent(true) // marco acrílico sobre el escritorio
        .with_icon(app_icon()); // cámara óxido en la barra de título

    let options = eframe::NativeOptions {
        viewport,
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };

    let initial_for_app = initial.clone();
    eframe::run_native(
        "RustyPics",
        options,
        Box::new(move |cc| {
            Ok(Box::new(Viewer::new(cc, initial_for_app.clone())))
        }),
    )
}

#[cfg(test)]
mod exif_tests {
    use super::*;

    /// Construye un bloque TIFF mínimo con un único tag 0x0112 (orientation).
    fn tiff_with_orientation(le: bool, orientation: u16) -> Vec<u8> {
        let mut t = Vec::new();
        let put16 = |t: &mut Vec<u8>, v: u16| {
            if le {
                t.extend_from_slice(&v.to_le_bytes());
            } else {
                t.extend_from_slice(&v.to_be_bytes());
            }
        };
        let put32 = |t: &mut Vec<u8>, v: u32| {
            if le {
                t.extend_from_slice(&v.to_le_bytes());
            } else {
                t.extend_from_slice(&v.to_be_bytes());
            }
        };
        if le {
            t.extend_from_slice(b"II");
        } else {
            t.extend_from_slice(b"MM");
        }
        put16(&mut t, 42);
        put32(&mut t, 8); // IFD0 en offset 8
        put16(&mut t, 1); // 1 entrada
        put16(&mut t, 0x0112); // tag Orientation
        put16(&mut t, 3); // SHORT
        put32(&mut t, 1); // count
        put16(&mut t, orientation);
        put16(&mut t, 0); // relleno del campo de 4 bytes
        put32(&mut t, 0); // siguiente IFD: ninguno
        t
    }

    fn jpeg_with_exif(le: bool, orientation: u16) -> Vec<u8> {
        let mut j = vec![0xFF, 0xD8];
        let mut seg = Vec::new();
        seg.extend_from_slice(b"Exif\0\0");
        seg.extend_from_slice(&tiff_with_orientation(le, orientation));
        let len = (seg.len() + 2) as u16;
        j.extend_from_slice(&[0xFF, 0xE1]);
        j.extend_from_slice(&len.to_be_bytes());
        j.extend_from_slice(&seg);
        j.extend_from_slice(&[0xFF, 0xDA, 0x00, 0x08, 1, 1, 1, 0, 63, 0]);
        j
    }

    fn png_with_exif(le: bool, orientation: u16) -> Vec<u8> {
        let mut p = Vec::new();
        p.extend_from_slice(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]);
        let data = tiff_with_orientation(le, orientation);
        p.extend_from_slice(&(data.len() as u32).to_be_bytes());
        p.extend_from_slice(b"eXIf");
        p.extend_from_slice(&data);
        p.extend_from_slice(&[0, 0, 0, 0]); // CRC dummy (no se valida)
        p
    }

    #[test]
    fn jpeg_orientation_le() {
        assert_eq!(exif_orientation(&jpeg_with_exif(true, 6)), Some(6));
        assert_eq!(exif_orientation(&jpeg_with_exif(true, 1)), Some(1));
    }

    #[test]
    fn jpeg_orientation_be() {
        assert_eq!(exif_orientation(&jpeg_with_exif(false, 8)), Some(8));
        assert_eq!(exif_orientation(&jpeg_with_exif(false, 3)), Some(3));
    }

    #[test]
    fn png_orientation_le_and_be() {
        assert_eq!(exif_orientation(&png_with_exif(true, 6)), Some(6));
        assert_eq!(exif_orientation(&png_with_exif(false, 8)), Some(8));
    }

    #[test]
    fn no_exif_returns_none() {
        assert_eq!(exif_orientation(&[0xFF, 0xD8, 0xFF, 0xE0, 0, 16]), None);
        assert_eq!(exif_orientation(&[0x89, b'P', b'N', b'G']), None);
        assert_eq!(exif_orientation(&[]), None);
    }

    #[test]
    fn orientation_transforms_dimensions() {
        // Imagen 4×2 con orientación 6 (90° CW): el resultado debe ser 2×4.
        let raw: Vec<u8> = (0..32u8).flat_map(|i| [i, i, i, 255]).collect();
        let img = image::RgbaImage::from_raw(4, 2, raw).unwrap();
        let bytes = jpeg_with_exif(true, 6);
        let out = apply_exif_orientation(img, &bytes);
        assert_eq!((out.width(), out.height()), (2, 4));
        // Orientación 1: sin cambio.
        let img2 = image::RgbaImage::from_raw(4, 2, vec![0u8; 32]).unwrap();
        let out2 = apply_exif_orientation(img2, &jpeg_with_exif(true, 1));
        assert_eq!((out2.width(), out2.height()), (4, 2));
    }
}

/// Ícono de la ventana (barra de título + taskbar): cámara en óxido,
/// PNG 256×256 incrustado.
fn app_icon() -> std::sync::Arc<egui::IconData> {
    std::sync::Arc::new(
        eframe::icon_data::from_png_bytes(APP_ICON_RUST_PNG).unwrap_or_else(|_| {
            // No debería pasar: el PNG está incrustado. Fallback: 1×1 gris.
            egui::IconData {
                rgba: vec![120u8; 4],
                width: 1,
                height: 1,
            }
        }),
    )
}