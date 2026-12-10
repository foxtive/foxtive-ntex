use crate::http::middlewares::{Middleware, MiddlewareFlow};
use crate::http::response::error::ResponseError;
use foxtive::App;
use foxtive::metrics::InfraEvent;
use ntex::service::{Ctx, Middleware as ServiceMiddleware, Service};
use ntex::web;
use ntex::web::{DefaultError, WebRequest, WebResponse};
use std::borrow::Cow;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Instant;
use tracing::{debug, error, info};
use web::WebError;

#[derive(Clone)]
pub struct MiddlewareChain {
    middlewares: Rc<Vec<Middleware>>,
}

impl MiddlewareChain {
    pub fn new(middlewares: Vec<Middleware>) -> Self {
        MiddlewareChain {
            middlewares: Rc::new(middlewares),
        }
    }

    /// Convenience method for single middleware
    pub fn single(middleware: Middleware) -> Self {
        Self::new(vec![middleware])
    }
}

impl<S> ServiceMiddleware<S, ()> for MiddlewareChain {
    type Service = MiddlewareChainInternal<S>;

    fn create(&self, _st: &(), service: S) -> Self::Service {
        MiddlewareChainInternal {
            service,
            middlewares: self.middlewares.clone(),
        }
    }
}

pub struct MiddlewareChainInternal<S> {
    service: S,
    middlewares: Rc<Vec<Middleware>>,
}

impl<S> Service<(), WebRequest<()>> for MiddlewareChainInternal<S>
where
    S: Service<(), WebRequest<()>, Res = WebResponse, Error = WebError<(), DefaultError>>,
{
    type Res = WebResponse;
    type Error = WebError<(), DefaultError>;

    ntex::forward_ready!((), service);

    async fn call(
        &self,
        request: WebRequest<()>,
        ctx: Ctx<'_, Self, ()>,
    ) -> Result<Self::Res, Self::Error> {
        let start = Instant::now();
        let (mut req, payload, state) = request.into_parts();
        info!("{} {}", req.method(), req.path());

        // Execute all "Before" middlewares in order
        for middleware in self.middlewares.iter() {
            if let Middleware::Before(mid) = middleware {
                let flow = mid
                    .handle(req)
                    .await
                    .map_err(|err| WebError::from_err(ResponseError::new(err)))?;

                match flow {
                    MiddlewareFlow::Continue(modified_req) => {
                        req = modified_req;
                    }
                    MiddlewareFlow::Respond(request, response) => {
                        return Ok(WebResponse::new(response, request));
                    }
                }
            }
        }

        // Call the actual handler
        let request = WebRequest::from_parts(req, payload, state);
        debug!("calling http controller -> method...");
        let mut response = ctx.call(&self.service, request).await?;

        // Execute all "After" middlewares in order
        for middleware in self.middlewares.iter() {
            if let Middleware::After(mid) = middleware {
                match mid.handle(response).await {
                    Ok(modified_resp) => {
                        response = modified_resp;
                    }
                    Err(err) => {
                        error!("[middleware-chain-error][after] {err:?}");
                        return Err(WebError::from_err(ResponseError::new(err)));
                    }
                }
            }
        }

        // Emit HTTP request metrics
        let duration = start.elapsed();
        let success = response.status().is_success() || response.status().is_redirection();
        if let Some(app) = response.request().app_value::<Arc<App>>()
            && let Some(metrics) = app.metrics()
        {
            metrics.record(&InfraEvent::OperationCompleted {
                operation: Cow::Borrowed("http_request"),
                duration,
                success,
            });
        }

        Ok(response)
    }
}
