use axum::{
    Form, Json,
    extract::FromRequest,
    http::{Request, StatusCode, header::CONTENT_TYPE},
};

pub enum JsonOrForm<T> {
    Json(T),
    Form(T),
}

impl<S, T> FromRequest<S> for JsonOrForm<T>
where
    T: serde::de::DeserializeOwned,
    S: Send + Sync,
{
    type Rejection = (StatusCode, String);

    async fn from_request(
        req: Request<axum::body::Body>,
        state: &S,
    ) -> Result<Self, Self::Rejection> {
        let content_type = req.headers().get(CONTENT_TYPE);
        let content_type = content_type
            .and_then(|value| value.to_str().ok())
            .unwrap_or("");

        if content_type.starts_with("application/json") {
            let Json(payload) = Json::<T>::from_request(req, state)
                .await
                .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
            Ok(Self::Json(payload))
        } else if content_type.starts_with("application/x-www-form-urlencoded") {
            let Form(payload) = Form::<T>::from_request(req, state)
                .await
                .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
            Ok(Self::Form(payload))
        } else {
            Err((
                StatusCode::UNSUPPORTED_MEDIA_TYPE,
                "Content-Type must be JSON or Form".into(),
            ))
        }
    }
}

impl<T> JsonOrForm<T> {
    pub fn into_inner(self) -> T {
        match self {
            JsonOrForm::Json(data) => data,
            JsonOrForm::Form(data) => data,
        }
    }
}
