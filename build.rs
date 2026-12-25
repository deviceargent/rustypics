// Incrusta el .ico como recurso PE para que Windows/Explorer muestre
// el ícono propio del binario (taskbar, "Abrir con", escritorio).
fn main() {
    #[cfg(windows)]
    {
        let mut res = winres::WindowsResource::new();
        res.set_icon("assets/icon.ico");
        res.set("ProductName", "RustyPics");
        res.set("FileDescription", "RustyPics - visor de imagenes ultraligero");
        res.set("OriginalFilename", "rustypics.exe");
        res.compile().expect("winres fallo al compilar el recurso de icono");
    }
}