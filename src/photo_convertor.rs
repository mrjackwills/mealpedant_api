use bytes::Bytes;
use image::EncodableLayout;
use image::error::EncodingError;
use std::path::PathBuf;
use tokio::io::AsyncWriteExt;
use tracing::error;

use crate::api_error::ApiError;
use crate::parse_env::AppEnv;
use crate::servers::ij;
use crate::{C, S};

#[derive(Debug, Clone)]
pub struct PhotoLocationEnv {
    original: String,
    converted: String,
    watermark: String,
}

impl PhotoLocationEnv {
    pub fn new(app_env: &AppEnv) -> Self {
        Self {
            converted: C!(app_env.location.photo_converted),
            original: C!(app_env.location.photo_original),
            watermark: C!(app_env.location.watermark),
        }
    }

    pub fn get_original_path(&self) -> PathBuf {
        PathBuf::from(&self.original)
    }

    pub fn get_converted_path(&self) -> PathBuf {
        PathBuf::from(&self.converted)
    }

    pub fn get_pathbuff(&self, photo: ij::PhotoName) -> PathBuf {
        let (base, name) = match photo {
            ij::PhotoName::Converted(name) => (&self.converted, name),
            ij::PhotoName::Original(name) => (&self.original, name),
        };

        let path = PathBuf::from(base);
        match (name.get(0..3), name.get(3..6)) {
            (Some(first), Some(second)) => path.join(first).join(second).join(name),
            _ => path.join(name),
        }
    }

    /// Remove an original and converted photo file, and remove each empty parent directory
    pub async fn remove_photo_pair(&self, original: ij::PhotoName, converted: ij::PhotoName) {
        for photo in [original, converted] {
            let path = self.get_pathbuff(photo);
            match tokio::fs::remove_file(&path).await {
                Ok(()) => {
                    if let Some(parent) = path.parent()
                        && let Ok(mut entries) = tokio::fs::read_dir(parent).await
                        && matches!(entries.next_entry().await, Ok(None))
                        && let Err(e) = tokio::fs::remove_dir(parent).await
                    {
                        error!(%e, "unable to remove empty photo directory");
                    }
                }
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
                Err(e) => error!(%e, "unable to remove photo file"),
            }
        }
    }
}
// Need to look into this
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct PhotoConvertor {
    pub original: String,
    pub converted: String,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Photo {
    pub file_name: String,
    pub data: Bytes,
}

impl PhotoConvertor {
    /// Write bytes to disk, create dir if doesn't exist
    async fn write_to_disk(filepath: &std::path::Path, data: &[u8]) -> Result<(), ApiError> {
        if let Some(dir) = filepath.parent() {
            tokio::fs::create_dir_all(dir).await?;
        }
        let mut file = tokio::fs::File::create_new(filepath).await?;
        file.write_all(data).await?;
        file.flush().await?;
        Ok(())
    }

    /// Generate a random file name for a photo,
    /// 32/33 chars include .jpg/.webp, first 26 is a ulid, then 1/0 depending on person, then is 1/0 depending if original, finally .jpg for original and .webp for converted
    /// [ulid:26][Dave/Jack][Original,Converted].[jpg/webp]
    /// [ulid:26][0/1]      [0/1]               .[jpg/webp]
    fn generate_name(name: &str, original: bool) -> Result<String, ApiError> {
        let person = match name {
            "D" => 0,
            "J" => 1,
            _ => return Err(ApiError::InvalidValue(S!("Invalid person"))),
        };
        Ok(format!(
            "{ulid}{person}{variant}.{file_type}",
            ulid = ulid::Ulid::generate().to_string().to_lowercase(),
            variant = i8::from(!original),
            file_type = if original { "jpg" } else { "webp" }
        ))
    }

    /// Remove a saved file, and then remove its parent directory if empty
    async fn remove_saved_file(filepath: &std::path::Path) {
        match tokio::fs::remove_file(filepath).await {
            Ok(()) => {
                if let Some(parent) = filepath.parent() {
                    let _ = tokio::fs::remove_dir(parent).await;
                }
            }
            Err(e) => {
                tracing::error!(%e, "unable to remove photo file");
            }
        }
    }

    /// Generate location for file, takes the file name, and creates a two deep nested folder based on first 6 chars
    fn generate_full_path(location: &str, file_name: &str) -> PathBuf {
        PathBuf::from(location)
            .join(file_name.chars().take(3).collect::<String>())
            .join(file_name.chars().skip(3).take(3).collect::<String>())
            .join(file_name)
    }

    /// Calculate the watermark origin, clamped to the image bounds
    fn watermark_origin(image: (u32, u32), watermark: (u32, u32)) -> (i64, i64) {
        (
            i64::from(image.0.saturating_sub(watermark.0).saturating_sub(4)),
            i64::from(image.1.saturating_sub(watermark.1).saturating_sub(4)),
        )
    }

    pub async fn convert_photo(
        original_photo: Photo,
        photo_env: &PhotoLocationEnv,
    ) -> Result<Self, ApiError> {
        let original_file_name = Self::generate_name(&original_photo.file_name, true)?;
        let converted_file_name = Self::generate_name(&original_photo.file_name, false)?;

        let original_bytes = original_photo.data.as_bytes().to_vec();

        let location_watermark = C!(photo_env.watermark);
        let converted_bytes = tokio::task::spawn_blocking(move || -> Result<Vec<u8>, ApiError> {
            let img =
                image::load_from_memory_with_format(&original_bytes, image::ImageFormat::Jpeg)?;

            let mut converted_img = img.resize(1000, 1000, image::imageops::FilterType::Lanczos3);
            let watermark = image::open(location_watermark)?;
            let (watermark_x, watermark_y) = Self::watermark_origin(
                (converted_img.width(), converted_img.height()),
                (watermark.width(), watermark.height()),
            );
            image::imageops::overlay(&mut converted_img, &watermark, watermark_x, watermark_y);

            let encoder = webp::Encoder::from_image(&converted_img).map_err(|_| {
                ApiError::ImageError(image::ImageError::Encoding(
                    EncodingError::from_format_hint(image::error::ImageFormatHint::Name(S!(
                        "webp"
                    ))),
                ))
            })?;
            let webp = encoder.encode(95.0);
            Ok(webp.to_vec())
        })
        .await??;

        let original_path = Self::generate_full_path(&photo_env.original, &original_file_name);
        let converted_path = Self::generate_full_path(&photo_env.converted, &converted_file_name);

        Self::write_to_disk(&original_path, original_photo.data.as_bytes())
            .await
            .map_err(|e| {
                tracing::error!(%e, "unable to save original photo");
                ApiError::Internal(S!("Unable to save image"))
            })?;

        if let Err(e) = Self::write_to_disk(&converted_path, &converted_bytes).await {
            tracing::error!(%e, "unable to save converted file");
            Self::remove_saved_file(&original_path).await;
            return Err(ApiError::Internal(S!("Unable to save image")));
        }

        Ok(Self {
            original: original_file_name,
            converted: converted_file_name,
        })
    }
}

/// cargo watch -q -c -w src/ -x 'test photo_convertor -- --test-threads=1 --nocapture'
#[cfg(test)]
mod tests {
    use super::PhotoConvertor;

    #[test]
    fn generate_name_rejects_invalid_person() {
        assert!(PhotoConvertor::generate_name("D", true).is_ok());
        assert!(PhotoConvertor::generate_name("J", false).is_ok());
        assert!(PhotoConvertor::generate_name("d", true).is_err());
        assert!(PhotoConvertor::generate_name("X", false).is_err());
        assert!(PhotoConvertor::generate_name("", true).is_err());
    }

    #[test]
    fn watermark_origin_clamps_to_zero() {
        assert_eq!(
            PhotoConvertor::watermark_origin((1000, 1000), (100, 50)),
            (896, 946)
        );
        assert_eq!(
            PhotoConvertor::watermark_origin((1, 1000), (200, 50)),
            (0, 946)
        );
        assert_eq!(PhotoConvertor::watermark_origin((10, 10), (20, 20)), (0, 0));
    }
}
