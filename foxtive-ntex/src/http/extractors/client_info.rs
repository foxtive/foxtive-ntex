use crate::error::HttpError;
use crate::ext::request::RequestExt;
use ntex::http::Payload;
use ntex::web::{FromRequest, HttpRequest, State};

pub struct ClientInfo {
    pub ip: Option<String>,
    pub ua: Option<String>,
}

impl ClientInfo {
    pub fn into_parts(self) -> (Option<String>, Option<String>) {
        (self.ip, self.ua)
    }
}

impl<St: State> FromRequest<St> for ClientInfo {
    type Error = HttpError;

    async fn from_request(
        _: &St,
        req: &HttpRequest,
        _payload: &mut Payload,
    ) -> Result<Self, Self::Error> {
        Ok(ClientInfo {
            ip: req.ip(),
            ua: req.user_agent(),
        })
    }
}
