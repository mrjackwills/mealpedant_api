pub mod ij {
    use crate::{
        C, S,
        api_error::ApiError,
        database::{FromModel, ModelMeal, Person},
        servers::deserializer::IncomingDeserializer as is,
    };

    use std::{error::Error, fmt, net::IpAddr};

    use axum::{
        extract::{
            FromRequest, FromRequestParts,
            rejection::{JsonDataError, JsonRejection},
        },
        http::{Request, request::Parts},
    };
    use jiff::civil::Date;
    use serde::{self, Deserialize, de::DeserializeOwned};
    use tracing::trace;

    #[cfg(test)]
    use serde::Serialize;
    use ulid::Ulid;

    /// attempt to extract the inner `serde_json::Error`, if that succeeds we can
    /// provide a more specific error
    // see https://docs.rs/axum/latest/axum/extract/index.html#accessing-inner-errors
    fn extract_serde_error<E>(e: E) -> ApiError
    where
        E: Error + 'static,
    {
        if let Some(err) = find_error_source::<JsonDataError>(&e) {
            let text = err.body_text();
            if text.contains("missing field") {
                return ApiError::MissingKey(
                    text.split_once("missing field `")
                        .map_or("", |f| f.1)
                        .split_once('`')
                        .map_or("", |f| f.0.trim())
                        .to_owned(),
                );
            } else if text.contains("unknown field") {
                return ApiError::InvalidValue(S!("invalid input"));
            } else if text.contains("at line") {
                return ApiError::InvalidValue(
                    text.split_once("at line")
                        .map_or("", |f| f.0)
                        .split_once(':')
                        .map_or("", |f| f.1)
                        .split_once(':')
                        .map_or("", |f| f.1.trim())
                        .to_owned(),
                );
            }
        }
        ApiError::Internal(S!("downcast error"))
    }

    /// attempt to downcast `err` into a `T` and if that fails recursively try and
    /// downcast `err`'s source
    fn find_error_source<'a, T>(err: &'a (dyn Error + 'static)) -> Option<&'a T>
    where
        T: Error + 'static,
    {
        err.downcast_ref::<T>().map_or_else(
            || err.source().and_then(|source| find_error_source(source)),
            Some,
        )
    }

    /// Two Factor Backup tokens can either be totp - [0-9]{6}, or backup tokens - [A-F0-9]{16}
    #[derive(Debug, Deserialize)]
    #[cfg_attr(test, derive(Serialize))]
    pub enum Token {
        Totp(String),
        Backup(String),
    }

    impl fmt::Display for Token {
        fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
            let x = match self {
                Self::Totp(token) | Self::Backup(token) => token,
            };
            write!(f, "{x}")
        }
    }

    #[derive(Debug, Deserialize, Clone, PartialEq, Eq)]
    #[cfg_attr(test, derive(Serialize))]
    /// [ulid:26][Dave/Jack][Original,Converted].[jpg/webp]
    /// [ulid:26][0/1]      [0/1]               .[jpg/webp]
    pub enum PhotoName {
        Original(String),
        Converted(String),
    }

    impl PhotoName {
        /// Dave photos 27th (26 using  0 index) char is always 0
        pub fn is_dave(&self) -> bool {
            match self {
                Self::Original(filename) | Self::Converted(filename) => {
                    filename.chars().nth(26) == Some('0')
                }
            }
        }

        /// Check the photo person char matches the meal person
        pub fn matches_person(&self, person: &Person) -> bool {
            self.is_dave() == matches!(person, Person::Dave)
        }
        /// Verify that a string matches the expected format
        pub fn valid_name(file_name: String) -> Option<Self> {
            if !file_name.is_ascii() {
                return None;
            }

            let path = std::path::Path::new(&file_name);

            let ext = path.extension()?;

            let is_jpg = ext.eq_ignore_ascii_case("jpg");
            let is_webp = ext.eq_ignore_ascii_case("webp");

            if !is_jpg && !is_webp {
                return None;
            }

            let len = if is_jpg { 32 } else { 33 };
            if file_name.chars().count() != len {
                return None;
            }

            let o_c = file_name.chars().nth(27)?;

            if (is_jpg && o_c != '0') || (is_webp && o_c != '1') {
                return None;
            }

            let (ulid, suffix) = file_name.split_at_checked(26)?;
            let suffix_chars = suffix
                .split_once('.')
                .unwrap_or_default()
                .0
                .chars()
                .collect::<Vec<char>>();

            if suffix_chars.len() != 2
                || !['0', '1'].contains(&suffix_chars[0])
                || !['0', '1'].contains(&suffix_chars[1])
            {
                return None;
            }
            if Ulid::from_string(ulid).is_err() {
                return None;
            }

            Some(if is_jpg {
                Self::Original(file_name)
            } else {
                Self::Converted(file_name)
            })
        }
    }

    /// Attempt to convert a string to a Photoname, by verifying the name is valid, and choose original/converted based on second char
    impl TryFrom<String> for PhotoName {
        type Error = ();

        fn try_from(value: String) -> Result<Self, Self::Error> {
            Self::valid_name(value).ok_or(())
        }
    }

    impl fmt::Display for PhotoName {
        fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
            let x = match self {
                Self::Original(file_name) | Self::Converted(file_name) => file_name,
            };
            write!(f, "{x}")
        }
    }

    #[derive(Debug, Deserialize, PartialEq, Eq)]
    #[cfg_attr(test, derive(Serialize))]
    pub enum LimitKey {
        Ip(IpAddr),
        Email(String),
    }

    pub struct IncomingJson<T>(pub T);

    /// Implement custom error handing for JSON extraction on incoming JSON
    /// Either return valid json (meeting a struct spec listed below), or return an ApiError
    /// Then each route handler, can use `IncomingJson(body): IncomingJson<T>`, to extract T into param body
    impl<S, T> FromRequest<S> for IncomingJson<T>
    where
        axum::Json<T>: FromRequest<S, Rejection = JsonRejection>,
        S: Send + Sync,
    {
        type Rejection = ApiError;

        async fn from_request(
            req: Request<axum::body::Body>,
            state: &S,
        ) -> Result<Self, Self::Rejection> {
            match axum::Json::<T>::from_request(req, state).await {
                Ok(value) => Ok(Self(value.0)),
                Err(rejection) => match rejection {
                    JsonRejection::JsonDataError(e) => Err(extract_serde_error(e)),
                    JsonRejection::JsonSyntaxError(_) => Err(ApiError::InvalidValue(S!("JSON"))),
                    JsonRejection::MissingJsonContentType(e) => {
                        trace!(%e);
                        Err(ApiError::InvalidValue(S!("\"application/json\" header")))
                    }
                    JsonRejection::BytesRejection(e) => {
                        trace!(%e);
                        trace!("BytesRejection");
                        Err(ApiError::InvalidValue(S!("Bytes Rejected")))
                    }
                    _ => Err(ApiError::Internal(String::from(
                        "IncomingJson from_request error",
                    ))),
                },
            }
        }
    }
    pub struct Path<T>(pub T);

    impl<S, T> FromRequestParts<S> for Path<T>
    where
        // these trait bounds are copied from `impl FromRequest for axum::extract::path::Path`
        T: DeserializeOwned + Send,
        S: Send + Sync,
    {
        type Rejection = ApiError;
        async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
            match axum::extract::Path::<T>::from_request_parts(parts, state).await {
                Ok(value) => Ok(Self(value.0)),
                Err(e) => Err(ApiError::InvalidValue(format!("invalid {e} param"))),
            }
        }
    }

    #[derive(Deserialize, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct Register {
        #[serde(deserialize_with = "is::name")]
        pub full_name: String,
        #[serde(deserialize_with = "is::email")]
        pub email: String,
        #[serde(deserialize_with = "is::password")]
        pub password: String,
        #[serde(deserialize_with = "is::invite")]
        pub invite: String,
    }

    #[derive(Deserialize, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct Signin {
        #[serde(deserialize_with = "is::email")]
        pub email: String,
        pub password: String,
        #[serde(default)]
        #[serde(deserialize_with = "is::option_token")]
        pub token: Option<Token>,
        pub remember: bool,
    }

    #[derive(Deserialize, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct Reset {
        #[serde(deserialize_with = "is::email")]
        pub email: String,
    }

    #[derive(Deserialize, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct SessionEmail {
        #[serde(deserialize_with = "is::email")]
        pub param: String,
    }

    #[derive(Deserialize, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct SessionUlid {
        #[serde(deserialize_with = "is::ulid")]
        pub param: Ulid,
    }

    #[derive(Deserialize, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct PasswordToken {
        #[serde(deserialize_with = "is::password")]
        pub password: String,
        #[serde(default)]
        #[serde(deserialize_with = "is::option_token")]
        pub token: Option<Token>,
    }

    #[derive(Deserialize, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct TwoFA {
        #[serde(deserialize_with = "is::token")]
        pub token: Token,
    }

    #[derive(Deserialize, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct TwoFAAlwaysRequired {
        #[serde(deserialize_with = "is::password")]
        pub password: String,
        pub always_required: bool,
        #[serde(default)]
        #[serde(deserialize_with = "is::option_token")]
        pub token: Option<Token>,
    }

    #[derive(Deserialize, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct BothPhoto {
        #[serde(deserialize_with = "is::photo_name_hex")]
        pub original: PhotoName,
        #[serde(deserialize_with = "is::photo_name_hex")]
        pub converted: PhotoName,
    }

    #[derive(Deserialize, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct PatchPassword {
        #[serde(deserialize_with = "is::password")]
        pub current_password: String,
        #[serde(deserialize_with = "is::password")]
        pub new_password: String,
        #[serde(default)]
        #[serde(deserialize_with = "is::option_token")]
        pub token: Option<Token>,
        pub remove_sessions: bool,
    }

    #[derive(Debug, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct DatePerson {
        #[serde(deserialize_with = "is::date")]
        pub date: Date,
        #[serde(deserialize_with = "is::person")]
        pub person: Person,
    }

    #[derive(Debug, Deserialize, PartialEq, Eq, Clone)]
    #[serde(try_from = "MealInput")]
    pub struct Meal {
        pub date: Date,
        pub category: String,
        pub person: Person,
        pub restaurant: bool,
        pub takeaway: bool,
        pub vegetarian: bool,
        pub description: String,
        pub photo_original: Option<PhotoName>,
        pub photo_converted: Option<PhotoName>,
    }

    #[derive(Debug, Deserialize)]
    #[serde(deny_unknown_fields)]
    struct MealInput {
        #[serde(deserialize_with = "is::date")]
        date: Date,
        #[serde(deserialize_with = "is::trimmed")]
        category: String,
        #[serde(deserialize_with = "is::person")]
        person: Person,
        restaurant: bool,
        takeaway: bool,
        vegetarian: bool,
        #[serde(deserialize_with = "is::trimmed")]
        description: String,
        #[serde(deserialize_with = "is::option_photo_name_hex")]
        #[serde(default)]
        photo_original: Option<PhotoName>,
        #[serde(deserialize_with = "is::option_photo_name_hex")]
        #[serde(default)]
        photo_converted: Option<PhotoName>,
    }

    impl Meal {
        /// Return the photo pair when both fields are set and match the meal person
        pub fn photo_pair(&self) -> Result<Option<(&PhotoName, &PhotoName)>, &'static str> {
            match (&self.photo_original, &self.photo_converted) {
                (None, None) => Ok(None),
                (Some(original), Some(converted)) => {
                    if original.matches_person(&self.person)
                        && converted.matches_person(&self.person)
                    {
                        Ok(Some((original, converted)))
                    } else {
                        Err("photo_person")
                    }
                }
                _ => Err("photo_pair"),
            }
        }
    }

    impl TryFrom<MealInput> for Meal {
        type Error = String;

        fn try_from(input: MealInput) -> Result<Self, Self::Error> {
            let meal = Self {
                date: input.date,
                category: input.category,
                person: input.person,
                restaurant: input.restaurant,
                takeaway: input.takeaway,
                vegetarian: input.vegetarian,
                description: input.description,
                photo_original: input.photo_original,
                photo_converted: input.photo_converted,
            };
            meal.photo_pair().map_err(|e| format!("meal: {e}"))?;
            Ok(meal)
        }
    }

    impl FromModel<ModelMeal> for Meal {
        type Item = Self;
        fn from_model(meal: ModelMeal) -> Result<Self, ApiError> {
            Ok(Self {
                date: meal.meal_date.to_jiff(),
                category: meal.category,
                person: Person::try_from(meal.person.as_str())?,
                restaurant: meal.restaurant,
                takeaway: meal.takeaway,
                vegetarian: meal.vegetarian,
                description: meal.description,
                // photo try
                photo_original: meal.photo_original.map(PhotoName::Original),
                photo_converted: meal.photo_converted.map(PhotoName::Converted),
            })
        }
    }

    impl FromModel<&ModelMeal> for Meal {
        type Item = Self;
        fn from_model(meal: &ModelMeal) -> Result<Self, ApiError> {
            Ok(Self {
                date: meal.meal_date.to_jiff(),
                category: C!(meal.category),
                person: Person::try_from(meal.person.as_str())?,
                restaurant: meal.restaurant,
                takeaway: meal.takeaway,
                vegetarian: meal.vegetarian,
                description: C!(meal.description),
                photo_original: meal
                    .photo_original
                    .as_ref()
                    .map(|original| PhotoName::Original(C!(original))),
                photo_converted: meal
                    .photo_converted
                    .as_ref()
                    .map(|converted| PhotoName::Converted(C!(converted))),
            })
        }
    }

    #[derive(Debug, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct MealPatch {
        #[serde(deserialize_with = "is::date")]
        pub original_date: Date,
        #[serde(deserialize_with = "is::person")]
        pub original_person: Person,
        pub meal: Meal,
    }

    #[derive(Debug, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct BackupPost {
        pub with_photos: bool,
    }

    #[derive(Debug, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct BackupDelete {
        #[serde(deserialize_with = "is::backup_name")]
        pub file_name: String,
    }

    #[derive(Debug, Deserialize)]
    #[serde(deny_unknown_fields)]
    #[cfg_attr(test, derive(Serialize))]
    pub struct UserPatch {
        pub active: Option<bool>,
        pub attempt: Option<bool>,
        #[serde(default, deserialize_with = "is::option_id")]
        pub password_reset_id: Option<i64>,
        pub reset: Option<bool>,
        pub two_fa_secret: Option<bool>,
    }

    #[derive(Debug, Deserialize)]
    #[serde(deny_unknown_fields)]
    #[cfg_attr(test, derive(Serialize))]
    pub struct AdminUserPatch {
        pub patch: UserPatch,
        #[serde(deserialize_with = "is::email")]
        pub email: String,
    }

    #[derive(Debug, Deserialize)]
    #[serde(deny_unknown_fields)]
    #[cfg_attr(test, derive(Serialize))]
    pub struct LimitDelete {
        #[serde(deserialize_with = "is::limit")]
        pub key: LimitKey,
    }

    #[derive(Debug, Deserialize)]
    #[serde(deny_unknown_fields)]
    #[cfg_attr(test, derive(Serialize))]
    pub struct EmailPost {
        #[serde(deserialize_with = "is::vec_email")]
        pub emails: Vec<String>,
        pub title: String,
        pub line_one: String,
        pub line_two: Option<String>,
        pub button_text: Option<String>,
        pub link: Option<String>,
    }
}

#[cfg(test)]
mod tests {
    use super::ij::Meal;

    const ULID: &str = "01dxh6kawgcs6wbfxppqtryn7p";

    fn meal_json(person: &str, original: Option<String>, converted: Option<String>) -> String {
        let photo_original =
            original.map_or_else(|| "null".to_owned(), |name| format!("\"{name}\""));
        let photo_converted =
            converted.map_or_else(|| "null".to_owned(), |name| format!("\"{name}\""));
        format!(
            r#"{{"date":"2020-01-01","category":"Breakfast","person":"{person}","restaurant":false,"takeaway":false,"vegetarian":false,"description":"Porridge","photo_original":{photo_original},"photo_converted":{photo_converted}}}"#
        )
    }

    #[test]
    fn meal_deserialize_photo_valid() {
        let jack_photo = Some(format!("{ULID}10.jpg"));
        let jack_converted = Some(format!("{ULID}11.webp"));
        let raw = meal_json("Jack", jack_photo, jack_converted);
        assert!(serde_json::from_str::<Meal>(&raw).is_ok());

        let raw = meal_json("Jack", None, None);
        assert!(serde_json::from_str::<Meal>(&raw).is_ok());
    }

    #[test]
    fn meal_deserialize_photo_one_sided() {
        let original = Some(format!("{ULID}10.jpg"));
        assert!(serde_json::from_str::<Meal>(&meal_json("Jack", original, None)).is_err());

        let converted = Some(format!("{ULID}11.webp"));
        assert!(serde_json::from_str::<Meal>(&meal_json("Jack", None, converted)).is_err());
    }

    #[test]
    fn meal_deserialize_photo_person_mismatch() {
        let original = Some(format!("{ULID}10.jpg"));
        let converted = Some(format!("{ULID}11.webp"));
        assert!(serde_json::from_str::<Meal>(&meal_json("Dave", original, converted)).is_err());

        let original = Some(format!("{ULID}00.jpg"));
        let converted = Some(format!("{ULID}01.webp"));
        assert!(serde_json::from_str::<Meal>(&meal_json("Dave", original, converted)).is_ok());
    }
}
