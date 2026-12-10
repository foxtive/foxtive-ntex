# Foxtive-Ntex Multipart Changelog

------

### 1.2.0

* bump(ntex-multipart): to version 4.3
* fix(error): handle `ntex_multipart::MultipartError` becoming `#[non_exhaustive]` — map the new `TooManyParts` variant and add an `Other(String)` catch-all to `NtexMultipartError`
* deps: relax `futures`, `serde_json`, `uuid`, `tokio` pins to caret ranges

### 1.1.0

* feat(ntex): add support for ntex v4
* refactor(error): move `status_code()` from `WebResponseError` trait to inherent method on `MultipartError`
* refactor(extractor): update `FromRequest` impl to accept state parameter per ntex v4 API

### 1.0.1

* chore: compatibility release for foxtive-ntex 1.1.0

### 1.0.0

* bump: aligned with foxtive-ntex v1.0 (foxtive v1 / DI refactor)
* docs: rewrote README

### 0.12.0 (2026-03-30)
* fix(multipart): replace `NtexError(ntex_multipart::MultipartError)` with `NtexError(NtexMultipartError)` to make `MultipartError` `Send + Sync` without `unsafe`

### 0.10.0 (2026-02-04)
* bump(ntex): to version 3.0.1

### 0.9.0 (2025-01-15)
* bump(crates): to their latest min versions

### 0.8.0 (2025-12-02)
* refactor(multipart): eagerly process multipart data to avoid issues with passing the multipart to another process

### 0.7.2 (2025-09-26)
* fix(validate): method now returns owned instance

### 0.7.1 (2025-09-25)
* feat(multipart): added several into_* methods to the Multipart struct that provide owned access to the data and files

### 0.7.0 (2025-09-25)
* refactor(validator): reimagine the impl to pass more meaningful error message

### 0.6.0 (2025-09-10)
* bump(ntex-rs): to version 2.16.0

### 0.5.0 (2025-08-05)
* bump(foxtive): to version 0.15

### 0.4.0 (2025-06-19)
* bump(foxtive): to version 0.14

### 0.3.4 (2025-06-14)
* bump(foxtive): to version 0.13.2

### 0.3.3 (2025-06-08)
* feat(multipart): add uuid support

### 0.3.2 (2025-06-08)
* feat(data-input): add 'post', 'post_or', 'post_opt' methods

### 0.3.0 (2025-06-06)
* feat(data-input): add 'inner', 'into_inner', 'parts', 'into_parts' methods

### 0.3.0 (2025-06-05)
* bump(crates): to latest versions

### 0.2.1 (2024-03-16)
* refactor(features): remove unused
