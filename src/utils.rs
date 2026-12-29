//! Utilidades compartidas del servidor (`REQ-TR-03`).

/// Resuelve una imagen local a `/products/{path}.jpg` o deja intacta una URL de Cloudinary.
pub fn get_image_path(path: &str) -> String {
    if path.starts_with("https://res.cloudinary.com") {
        path.to_string()
    } else {
        format!("/products/{path}.jpg")
    }
}

#[cfg(test)]
mod tests {
    use super::get_image_path;

    #[test]
    fn resuelve_imagen_local_y_url_remota() {
        assert_eq!(get_image_path("cafe_01"), "/products/cafe_01.jpg");
        let remote = "https://res.cloudinary.com/demo/image/upload/x.jpg";
        assert_eq!(get_image_path(remote), remote);
    }
}
