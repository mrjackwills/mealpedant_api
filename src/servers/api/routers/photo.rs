use std::fmt;
use tower_http::limit::RequestBodyLimitLayer;

use crate::{
    C, S,
    api_error::ApiError,
    define_routes,
    database::admin_queries,
    photo_convertor::{Photo, PhotoConvertor},
    servers::{
        Outgoing,
        api::{ApiRouter, ApiState},
        authentication::is_admin,
        deserializer::IncomingDeserializer,
        ij, oj,
    },
};

use axum::{
    Router,
    extract::{DefaultBodyLimit, Multipart, State},
    handler::Handler,
    middleware,
    routing::delete,
};

const TEN_MB: usize = 10 * 1024 * 1024;

define_routes! {
    PhotoRoutes,
    "/photo",
    Base => ""
}

enum PhotoResponses {
    ImageInvalid,
}

impl fmt::Display for PhotoResponses {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let disp = match self {
            Self::ImageInvalid => S!("Image invalid"),
        };
        write!(f, "{disp}")
    }
}
pub struct PhotoRouter;

impl ApiRouter for PhotoRouter {
    fn create_router(state: &ApiState) -> Router<ApiState> {
        Router::new()
            .route(
                &PhotoRoutes::Base.addr(),
                delete(Self::photo_delete).post(
                    Self::photo_post
                        .layer(DefaultBodyLimit::disable())
                        .layer(RequestBodyLimitLayer::new(TEN_MB)),
                ),
            )
            .layer(middleware::from_fn_with_state(C!(state), is_admin))
    }
}

impl PhotoRouter {
    /// Only allow jpg images
    fn validate_mime_type(mime_type: &str) -> bool {
        mime_type.to_lowercase() == "image/jpeg" || mime_type.to_lowercase() == "image/jpg"
    }

    /// Convert, and save, an uploaded photo
    async fn photo_post(
        State(state): State<ApiState>,
        mut multipart: Multipart,
    ) -> Result<Outgoing<oj::Photo>, ApiError> {
        match multipart.next_field().await? {
            Some(field) => {
                let file_name = field
                    .file_name()
                    .unwrap_or_default()
                    .to_string()
                    .split_once('.')
                    .unwrap_or_default()
                    .0
                    .to_owned();

                let content_type = field.content_type().unwrap_or_default().to_string();
                let data = field.bytes().await?;

                if !Self::validate_mime_type(&content_type)
                    || !IncomingDeserializer::parse_photo_name(&file_name)
                    || data.is_empty()
                {
                    return Err(ApiError::InvalidValue(
                        PhotoResponses::ImageInvalid.to_string(),
                    ));
                }

                let converted =
                    PhotoConvertor::convert_photo(Photo { file_name, data }, &state.photo_env)
                        .await?;
                Ok((
                    axum::http::StatusCode::OK,
                    oj::OutgoingJson::new(oj::Photo {
                        converted: converted.converted,
                        original: converted.original,
                    }),
                ))
            }
            _ => Err(ApiError::InvalidValue(
                PhotoResponses::ImageInvalid.to_string(),
            )),
        }
    }

    /// Delete original & converted photos
    async fn photo_delete(
        State(state): State<ApiState>,
        ij::IncomingJson(body): ij::IncomingJson<ij::BothPhoto>,
    ) -> Result<axum::http::StatusCode, ApiError> {
        if admin_queries::ActivePhoto::in_use(&state.postgres, &body.original).await?
            || admin_queries::ActivePhoto::in_use(&state.postgres, &body.converted).await?
        {
            return Err(ApiError::InvalidValue(S!("Photo in use")));
        }
        let original_path = state.photo_env.get_pathbuff(C!(body.original));
        let converted_path = state.photo_env.get_pathbuff(C!(body.converted));
        if !tokio::fs::try_exists(&original_path).await?
            || !tokio::fs::try_exists(&converted_path).await?
        {
            return Err(ApiError::NotFound(S!("unknown file")));
        }
        state
            .photo_env
            .remove_photo_pair(body.original, body.converted)
            .await;
        Ok(axum::http::StatusCode::OK)
    }
}

/// Use reqwest to test against real server
/// cargo watch -q -c -w src/ -x 'test api_router_photo -- --test-threads=1 --nocapture'
#[cfg(test)]
#[expect(clippy::pedantic, clippy::unwrap_used)]
mod tests {

    use std::collections::HashMap;
    use std::path::PathBuf;

    use reqwest::StatusCode;

    use super::{PhotoRouter, PhotoRoutes};
    use crate::C;
    use crate::helpers::gen_random_hex;
    use crate::servers::api_tests::{Response, base_url, start_both_servers};

    #[test]
    // Only allow jpg or JPEG as mime types
    fn mime_test() {
        // All Valid
        assert!(PhotoRouter::validate_mime_type("IMAGE/JPG"));
        assert!(PhotoRouter::validate_mime_type("IMAGE/JPEG"));
        assert!(PhotoRouter::validate_mime_type("image/jpg"));
        assert!(PhotoRouter::validate_mime_type("ImAGe/JPeG"));

        // All Invalid
        assert!(!PhotoRouter::validate_mime_type("img/jpg"));
        assert!(!PhotoRouter::validate_mime_type("image/gif"));
        assert!(!PhotoRouter::validate_mime_type(&gen_random_hex(8)));
    }

    #[tokio::test]
    /// Unauthenticated user unable to access "/" route
    async fn api_router_photo_unauthenticated() {
        let test_setup = start_both_servers().await;
        let url = format!(
            "{}{}",
            base_url(&test_setup.app_env),
            PhotoRoutes::Base.addr()
        );
        let client = reqwest::Client::new();

        let result = client.post(&url).send().await.unwrap();
        assert_eq!(result.status(), StatusCode::FORBIDDEN);
        let result = result.json::<Response>().await.unwrap().response;
        assert_eq!(result, "Invalid Authentication");

        let result = client.delete(&url).send().await.unwrap();
        assert_eq!(result.status(), StatusCode::FORBIDDEN);
        let result = result.json::<Response>().await.unwrap().response;
        assert_eq!(result, "Invalid Authentication");
    }

    #[tokio::test]
    /// non-admin user unable to access "/" route
    async fn api_router_photo_not_admin() {
        let mut test_setup = start_both_servers().await;
        let authed_cookie = test_setup.authed_user_cookie().await;
        let url = format!(
            "{}{}",
            base_url(&test_setup.app_env),
            PhotoRoutes::Base.addr()
        );
        let client = reqwest::Client::new();

        let result = client
            .post(&url)
            .header("cookie", &authed_cookie)
            .send()
            .await
            .unwrap();

        assert_eq!(result.status(), StatusCode::FORBIDDEN);
        let result = result.json::<Response>().await.unwrap().response;
        assert_eq!(result, "Invalid Authentication");

        let result = client
            .delete(&url)
            .header("cookie", authed_cookie)
            .send()
            .await
            .unwrap();

        assert_eq!(result.status(), StatusCode::FORBIDDEN);
        let result = result.json::<Response>().await.unwrap().response;
        assert_eq!(result, "Invalid Authentication");
    }

    #[tokio::test]
    /// Invalid image name
    async fn api_router_photo_post_invalid_name() {
        let mut test_setup = start_both_servers().await;
        let authed_cookie = test_setup.authed_user_cookie().await;
        test_setup.make_user_admin().await;
        let url = format!(
            "{}{}",
            base_url(&test_setup.app_env),
            PhotoRoutes::Base.addr()
        );
        let client = reqwest::Client::new();

        let test_file = std::fs::read("/workspaces/backend/docker/data/test_image.jpg").unwrap();
        let part = reqwest::multipart::Part::bytes(C!(test_file))
            .file_name("2022-01-01_J")
            .mime_str("image/jpeg")
            .unwrap();

        let form = reqwest::multipart::Form::new().part("file", part);

        let result = client
            .post(&url)
            .multipart(form)
            .header("cookie", &authed_cookie)
            .send()
            .await
            .unwrap();

        assert_eq!(result.status(), StatusCode::BAD_REQUEST);
        let result = result.json::<Response>().await.unwrap().response;
        assert_eq!("Image invalid", result);

        let part = reqwest::multipart::Part::bytes(C!(test_file))
            .file_name("2022-01-01_I.jpg")
            .mime_str("image/jpeg")
            .unwrap();
        let form = reqwest::multipart::Form::new().part("file", part);
        let result = client
            .post(&url)
            .multipart(form)
            .header("cookie", &authed_cookie)
            .send()
            .await
            .unwrap();

        assert_eq!(result.status(), StatusCode::BAD_REQUEST);
        let result = result.json::<Response>().await.unwrap().response;
        assert_eq!("Image invalid", result);

        let part = reqwest::multipart::Part::bytes(test_file)
            .file_name("2022-13-01_J.jpg")
            .mime_str("image/jpeg")
            .unwrap();
        let form = reqwest::multipart::Form::new().part("file", part);
        let result = client
            .post(&url)
            .multipart(form)
            .header("cookie", &authed_cookie)
            .send()
            .await
            .unwrap();

        assert_eq!(result.status(), StatusCode::BAD_REQUEST);
        let result = result.json::<Response>().await.unwrap().response;
        assert_eq!("Image invalid", result);
    }

    #[tokio::test]
    /// Invalid image mime
    async fn api_router_photo_post_invalid_mime() {
        let mut test_setup = start_both_servers().await;
        let authed_cookie = test_setup.authed_user_cookie().await;
        test_setup.make_user_admin().await;
        let url = format!(
            "{}{}",
            base_url(&test_setup.app_env),
            PhotoRoutes::Base.addr()
        );
        let client = reqwest::Client::new();

        let test_file = std::fs::read("/workspaces/backend/docker/data/test_image.jpg").unwrap();
        let part = reqwest::multipart::Part::bytes(C!(test_file))
            .file_name("2022-01-01_J")
            .mime_str("imag/jpeg")
            .unwrap();

        let form = reqwest::multipart::Form::new().part("file", part);

        let result = client
            .post(&url)
            .multipart(form)
            .header("cookie", &authed_cookie)
            .send()
            .await
            .unwrap();

        assert_eq!(result.status(), StatusCode::BAD_REQUEST);
        let result = result.json::<Response>().await.unwrap().response;
        assert_eq!("Image invalid", result);

        let part = reqwest::multipart::Part::bytes(C!(test_file))
            .file_name("2022-01-01_J")
            .mime_str("image/gif")
            .unwrap();

        let form = reqwest::multipart::Form::new().part("file", part);

        let result = client
            .post(&url)
            .multipart(form)
            .header("cookie", &authed_cookie)
            .send()
            .await
            .unwrap();

        assert_eq!(result.status(), StatusCode::BAD_REQUEST);
        let result = result.json::<Response>().await.unwrap().response;
        assert_eq!("Image invalid", result);

        let part = reqwest::multipart::Part::bytes(C!(test_file))
            .file_name("2022-01-01_J")
            .mime_str("image/jpe")
            .unwrap();

        let form = reqwest::multipart::Form::new().part("file", part);

        let result = client
            .post(&url)
            .multipart(form)
            .header("cookie", &authed_cookie)
            .send()
            .await
            .unwrap();

        assert_eq!(result.status(), StatusCode::BAD_REQUEST);
        let result = result.json::<Response>().await.unwrap().response;
        assert_eq!("Image invalid", result);
    }

    #[tokio::test]
    /// Invalid image size
    async fn api_router_photo_post_invalid_size() {
        let mut test_setup = start_both_servers().await;
        let authed_cookie = test_setup.authed_user_cookie().await;
        test_setup.make_user_admin().await;
        let url = format!(
            "{}{}",
            base_url(&test_setup.app_env),
            PhotoRoutes::Base.addr()
        );
        let client = reqwest::Client::new();

        // empty
        let len = 0;
        let test_file = vec![0u8; len];

        let part = reqwest::multipart::Part::bytes(C!(test_file))
            .file_name("2022-01-01_J")
            .mime_str("image/jpeg")
            .unwrap();

        let form = reqwest::multipart::Form::new().part("file", part);

        let result = client
            .post(&url)
            .multipart(form)
            .header("cookie", &authed_cookie)
            .send()
            .await
            .unwrap();

        assert_eq!(result.status(), StatusCode::BAD_REQUEST);
        let result = result.json::<Response>().await.unwrap().response;
        assert_eq!("Image invalid", result);

        // > 10mb
        let len = 11 * 1024 * 1024;
        let test_file = vec![0u8; len];

        let part = reqwest::multipart::Part::bytes(C!(test_file))
            .file_name("2022-01-01_J")
            .mime_str("image/jpeg")
            .unwrap();

        let form = reqwest::multipart::Form::new().part("file", part);

        let result = client
            .post(&url)
            .multipart(form)
            .header("cookie", &authed_cookie)
            .send()
            .await
            .unwrap();
        assert_eq!(result.status(), StatusCode::PAYLOAD_TOO_LARGE);
        let result = result.text().await.unwrap();
        assert_eq!("length limit exceeded", result);
    }

    #[tokio::test]
    /// Photo can be uploaded and converted correctly
    async fn api_router_photo_post_ok() {
        let mut test_setup = start_both_servers().await;
        let authed_cookie = test_setup.authed_user_cookie().await;
        test_setup.make_user_admin().await;
        let url = format!(
            "{}{}",
            base_url(&test_setup.app_env),
            PhotoRoutes::Base.addr()
        );
        let client = reqwest::Client::new();

        let test_file = std::fs::read("/workspaces/backend/docker/data/test_image.jpg").unwrap();
        let part = reqwest::multipart::Part::bytes(test_file)
            .file_name("J.jpg")
            .mime_str("image/jpeg")
            .unwrap();

        let form = reqwest::multipart::Form::new().part("file", part);

        let result = client
            .post(&url)
            .multipart(form)
            .header("cookie", &authed_cookie)
            .send()
            .await
            .unwrap();

        assert_eq!(result.status(), StatusCode::OK);
        let result = result.json::<Response>().await.unwrap().response;
        assert!(result["converted"].is_string());
        assert!(result["original"].is_string());

        let original_name = PathBuf::from(
            format!(
                "{}/{}/{}/{}",
                test_setup.app_env.location.photo_original,
                &result["original"].as_str().unwrap()[0..3],
                &result["original"].as_str().unwrap()[3..6],
                result["original"]
            )
            .replace('"', ""),
        );

        // Make sure original is on disk as a file
        let original_photo = std::fs::metadata(&original_name);
        assert!(original_photo.is_ok());
        assert!(original_photo.as_ref().unwrap().is_file());

        let converted_name = PathBuf::from(
            format!(
                "{}/{}/{}/{}",
                test_setup.app_env.location.photo_converted,
                &result["converted"].as_str().unwrap()[0..3],
                &result["converted"].as_str().unwrap()[3..6],
                result["converted"]
            )
            .replace('"', ""),
        );
        // Make sure converted is on disk as a file
        let converted_photo = std::fs::metadata(&converted_name);
        assert!(converted_photo.is_ok());
        assert!(converted_photo.as_ref().unwrap().is_file());

        // Check original is larger file size than converted
        assert!(original_photo.unwrap().len() > converted_photo.unwrap().len());

        if let Some(parent) = &original_name.parent() {
            std::fs::remove_file(&original_name).unwrap();
            std::fs::remove_dir(parent).unwrap();
        }
        if let Some(parent) = &converted_name.parent() {
            std::fs::remove_file(&converted_name).unwrap();
            std::fs::remove_dir(parent).unwrap();
        }
    }

    #[tokio::test]
    /// valid filename, but not on disk, returns 400 bad request
    async fn api_router_photo_delete_unknown_image() {
        let mut test_setup = start_both_servers().await;
        let authed_cookie = test_setup.authed_user_cookie().await;
        test_setup.make_user_admin().await;
        let url = format!(
            "{}{}",
            base_url(&test_setup.app_env),
            PhotoRoutes::Base.addr()
        );
        let client = reqwest::Client::new();

        let body = HashMap::from([
            ("original", "01jqhm4ybhc9n4ehpd979ynwtd10.jpg"),
            ("converted", "01jqhm5hjyzbbz9qkdex2zq8gt11.webp"),
        ]);

        let result = client
            .delete(&url)
            .json(&body)
            .header("cookie", &authed_cookie)
            .send()
            .await
            .unwrap();

        assert_eq!(result.status(), StatusCode::NOT_FOUND);
        let result = result.json::<Response>().await.unwrap().response;
        assert_eq!(result, "unknown file");
    }

    #[tokio::test]
    /// images correctly delete from disk
    async fn api_router_photo_delete_ok() {
        let mut test_setup = start_both_servers().await;
        let authed_cookie = test_setup.authed_user_cookie().await;
        test_setup.make_user_admin().await;
        let url = format!(
            "{}{}",
            base_url(&test_setup.app_env),
            PhotoRoutes::Base.addr()
        );
        let client = reqwest::Client::new();

        let test_file = std::fs::read("/workspaces/backend/docker/data/test_image.jpg").unwrap();
        let part = reqwest::multipart::Part::bytes(test_file)
            .file_name("J.jpg")
            .mime_str("image/jpeg")
            .unwrap();

        let form = reqwest::multipart::Form::new().part("file", part);

        let result = client
            .post(&url)
            .multipart(form)
            .header("cookie", &authed_cookie)
            .send()
            .await
            .unwrap();

        assert_eq!(result.status(), StatusCode::OK);
        let result = result.json::<Response>().await.unwrap().response;
        let converted = result["converted"].to_string().replace('"', "");
        let original = result["original"].to_string().replace('"', "");

        let body = HashMap::from([("original", &original), ("converted", &converted)]);

        let result = client
            .delete(&url)
            .json(&body)
            .header("cookie", &authed_cookie)
            .send()
            .await
            .unwrap();

        assert_eq!(result.status(), StatusCode::OK);

        let original_path = format!(
            "{}/{}",
            test_setup.app_env.location.photo_original, original
        );
        let converted_path = format!(
            "{}/{}",
            test_setup.app_env.location.photo_converted, converted
        );
        assert!(std::fs::metadata(original_path).is_err());
        assert!(std::fs::metadata(converted_path).is_err());
    }
}
