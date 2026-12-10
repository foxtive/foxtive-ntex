# Foxtive-Ntex Changelog

------

### 1.4.0 (2026-12-10)

* bump(ntex): to version 4.12.3
* bump(foxtive): to version 1.7.0
* bump(jsonwebtoken): to version 12.0
* bump(ntex-files): to version 4.8
* bump(ntex-cors): to version 4.3
* bump(ntex-tls): to version 4.3
* bump(foxtive-ntex-multipart): to version 1.2
* refactor(extractors,server): migrate deprecated `HttpRequest::app_state()` to `app_value()` and `WebAppConfig::set_state()` to `set_value()` (deprecated since ntex 4.7.0)
* fix(jwt): handle `DecodingKey::from_secret()` / `EncodingKey::from_secret()` now returning `Result` in jsonwebtoken 12
* refactor(features): remove unused `strum` optional dependency and its feature flag
* style: apply `cargo fmt` across long `from_request` signatures

Note: the `strum` feature was removed. It was a no-op (never referenced in code); downstream configs enabling `foxtive-ntex/strum` should drop it.

### 1.3.0 (2026-10-07)

* **BREAKING** fix(server): remove call to `foxtive::setup::load_environment_variables()` which is now crate-private in foxtive 1.4.0
* **BREAKING** bump(foxtive): to version 1.4.1
* feat(server): add `ServerBuilder::panic_hook(bool)` for structured panic logging with backtrace support
* feat(export): re-export `ScopedEnv`, `App`, `AppBuilder`, and `Arc` from foxtive for convenience
* deprecate(server): `ServerBuilder::tracing()` - use `AppBuilder::tracing()` instead for builder-level initialization
* deprecate(server): `init_bootstrap()` - use `AppBuilder::tracing()` and `AppBuilder::env_files()` instead
* refactor(server): directly call `foxtive::setup::trace::init_tracing()` instead of deprecated `init_bootstrap()`
* docs(lib): add re-exports section for better ergonomics

#### Migration Guide

**Before (v1.3.x):**
```rust
let app = App::builder("MyApp", "MYAPP")
    .environment(Environment::Development)
    .build()
    .await?;

ServerBuilder::create("0.0.0.0", 8080, app)
    .tracing(Tracing::default())
    .run()
    .await?;
```

**After (v1.3.0):**
```rust
// Initialize tracing and env files at the builder level
let app = App::builder("MyApp", "MYAPP")
    .tracing(Tracing::default())
    .env_files([".env"])
    .environment(Environment::Development)
    .build()
    .await?;

// Server no longer handles tracing/env initialization
ServerBuilder::create("0.0.0.0", 8080, app)
    .panic_hook(true)  // Optional: enable structured panic logging
    .run()
    .await?;
```

**Key Changes:**
1. Use `AppBuilder::tracing()` instead of `ServerBuilder::tracing()` for earlier tracing initialization
2. Use `AppBuilder::env_files()` for fail-fast `.env` loading (replaces automatic env loading)
3. Use `App::load_env_files()` for explicit env file loading with `ScopedEnv` return
4. New `ServerBuilder::panic_hook()` enables structured panic logging with backtrace support
5. Access `ScopedEnv` via `foxtive_ntex::ScopedEnv` for prefix-bound env-var reading

### 1.2.0

* bump(crates): to their latest min versions

### 1.1.0

* feat(shutdown): add `ShutdownSignal` for programmatic server shutdown (ntex mpsc pattern)
* feat(shutdown): bridge `app.shutdown()` to also stop the ntex server — calling foxtive's shutdown now triggers graceful server stop
* feat(shutdown): `ShutdownSignal` is auto-registered in `AppState` under key `"shutdown_signal"`
* feat(example): add `programmatic_shutdown` example demonstrating both `ShutdownSignal` and `app.shutdown()` approaches
* test: add unit tests for `ShutdownSignal` (trigger, idempotent, concurrent, receiver-dropped)
* test: add unit tests for the `app.shutdown()` bridge pattern

### 1.0.0

* **BREAKING**: moved from global state to dependency injection — `ServerBuilder` now takes `Arc<App>` instead of `FoxtiveSetup`
* **BREAKING**: removed `fox_state` global accessor; use `req.service::<T>()` or `fox_service::<T>(req)` instead
* **BREAKING**: `start()` callback now receives `Arc<App>` for DI access during bootstrap
* feat(server): added `configure()` for raw ntex `ServiceConfig` routing (replaces `route_factory` when set)
* feat(server): added `raw_configure()` for additive route registration
* feat(server): added `health_check_path()` for built-in health check endpoint
* feat(server): added `register_shutdown_service()` directly on `ServerBuilder`
* refactor: `App` from foxtive v1 is now the DI container at the core of the framework
* refactor: `ShutdownRegistry` and `ShutdownConfig` now exported at crate root
* docs: rewrote README with DI-first examples and updated migration guide

### 0.31.0 (2026-05-16)
* feat(config): added `BodyConfig` with separate limits for JSON, string, and byte bodies
* feat(config): deprecated `JsonConfig` in favor of `BodyConfig`
* feat(extractors): `JsonBody<T>` now discards raw JSON after deserialization (memory optimization)
* feat(extractors): removed `.body()` and `.into_body()` from `JsonBody` (raw JSON no longer stored)
* feat(extractors): added `route_factory_arc()` method to accept pre-wrapped `Arc` route factories
* refactor(config): renamed `boot_thread()` to `route_factory()` (old name deprecated)
* refactor(extractors): deleted `DeJsonBody` (use `JsonBody<T>` with automatic deserialization)
* refactor(extractors): `JsonBody<T>` implements `Deref`/`DerefMut` for direct field access
* fix(extractors): added size limit checks to `StringBody` and `ByteBody` (DoS protection)
* fix(extractors): `ByteBody::as_utf8()` now returns `&str` instead of cloning (zero-copy)

### 0.30.0 (2026-03-30)
* bump(foxtive-ntex-multipart): to version 0.12.0 to fix Send issue with the error type 

### 0.28.0 (2026-03-11)
* bump(foxtive): to version 0.24.0

### 0.27.0 (2026-02-04)
* bump(foxtive): to version 0.23.0

### 0.26.0 (2026-02-04)
* bump(ntex): to version 3.0.1

### 0.25.1 (2026-01-15)
* bump(crates): to their latest min versions

### 0.25.0 (2025-01-15)
* bump(crates): to their latest min versions

### 0.24.1 (2025-12-02)
* bump(crates): to their latest min versions

### 0.24.0 (2025-11-12)
* refactor(middleware): replace MiddlewareExecutor with unified MiddlewareChain

### 0.23.3 (2025-11-12)
* feat(responder): add .respond_undecorated() .respond_undecorated_code() to send json resp without decoration

### 0.23.2 (2025-10-13)
* fix(cors): buggy cors setter

### 0.23.1 (2025-10-13)
* fix(cors): set send_wildcard after collecting origins

### 0.23.0 (2025-10-03)
* feat(HttpError): impl JsonError for HttpError
* feat(jsonwebtoken): bumped to v10.0.0

### 0.22.3 (2025-09-25)
* fix(multipart): avoid logging unnecessary error logs

### 0.22.2 (2025-09-25)
* fix(validator): return meaningful info

### 0.22.1 (2025-09-19)
* fix(http): auto handle JointError to allow propagating blocking error in handler

### 0.22.0 (2025-09-16)
* refactor(middleware): introduced BeforeMiddleware & AfterMiddleware
* feat(json): add JsonConfig to control max body size

### 0.21.1 (2025-09-11)
* fix(ext): module should be public

### 0.21.0 (2025-09-11)
* refactor(responder): move impl to http module
* refactor(app-state): move impl to "ext" module
* refactor(request): move impl to "ext" module
* refactor(http): remove unneeded code in favour of 

### 0.20.0 (2025-09-10)
* bump(ntex-rs): to version 2.16.0

### 0.19.0 (2025-08-14)
* bump(foxtive): to version 0.17

### 0.18.0 (2025-08-14)
* refactor(log): migrate to 'tracing' 
* bump(foxtive): to version 0.16
* fix(setup): avoid panics

### 0.17.0 (2025-08-05)
* bump(foxtive): to version 0.15

### 0.16.0 (2025-06-19)
* bump(foxtive): to version 0.14

### 0.15.2 (2025-06-14)
* bump(foxtive): to version 0.13.2

### 0.15.1 (2025-06-09)
* bump(ntex-cors): to version 2.1.0

### 0.15.0 (2025-06-09)
* bump(ntex): to version 2.15
* bump(ntex-files): to version 2.1.0
* bump(ntex-cors): to version 2.1.0

### 0.14.0 (2025-06-08)
* feat(multipart): add uuid support
* feat(data-input): add 'post', 'post_or', 'post_opt' methods

### 0.13.0 (2025-06-08)
* bump(foxtive): to version 0.13

### 0.12.2 (2025-06-08)
* bump(foxtive-ntex-multipart): to version 0.x.x

### 0.12.1 (2025-06-05)
* bump(foxtive-ntex-multipart): to version 0.3.0

### 0.12.0 (2025-06-25)
* feat(DeJsonBody): impl Deref & DerefMut
* bump(ntex): to version 2.14.0

### 0.11.0 (2025-06-14)
* feat(extractors): add DeJsonBody
* bump(foxtive): to version 0.10

### 0.10.0 (2025-05-23)
* bump(foxtive): to version 0.10

### 0.9.0 (2025-05-07)
* feat(string-body): extractor for string body
* feat(byte-body): extractor for byte body
* feat(jwt-auth-token): extractor for bearer token extraction from header and decoding
* deprecate(json-body.raw()): use body() instead

### 0.8.0 (2025-04-20)
* bump(foxtive): to version 0.8

### 0.7.0 (2025-04-20)
* bump(foxtive): to version 0.7

### 0.6.2 (2025-04-02)
* feat(message): impl AppMessageExt for Result<AppMessage, BlockingError<AppMessage>>

### 0.6.1 (2025-04-01)
* feat(message): log errors to console before sending them as response

### 0.6.0 (2025-03-28)
* feat(message): added AppMessageExt to provide .respond() for AppMessage

### 0.5.6 (2025-03-28)
* fix(client-info): use HttpError as error type

### 0.5.5 (2025-03-27)
* fix(json-body): ensure bad request is returned when there's a deserialization error

### 0.5.4 (2025-03-27)
* fix(json-body): return bad request error when deserialization fails

### 0.5.3 (2025-03-27)
* fix(http-error): convert and return proper error response

### 0.5.2 (2025-03-22)
* fix(message): return json-formatted error message

### 0.5.1 (2025-03-17)
* bump(foxtive): to fix app message issue

### 0.5.0 (2025-03-16)
* refactor(features): remove unused
* feat(error): impl from validator::ValidationErrors & foxtive_ntex_multipart::MultipartError

### 0.4.0 (2025-03-16)
* fix: renamed 'FOXTIVE_WEB' to 'FOXTIVE_NTEX'

### 0.3.0
* feat(http): introduced HttpError to handle crate-level error

### 0.2.1
* fix(result): 'is_empty' should return false when value is present
* fix(responder): should return appropriate status code

### 0.2.0
* refactor(defs): renamed to 'ext'
* impl From<Error> for ResponseError
* HttpResult is now Result<ntex::web::HttpResponse, ResponseError>

