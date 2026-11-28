# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased](https://github.com/LDeakin/maybe_send_sync/compare/v0.1.2...HEAD)

## [0.1.2](https://github.com/LDeakin/maybe_send_sync/releases/tag/v0.1.2) - 2026-11-29

### Added
- `auto` feature: relax `MaybeSend`/`MaybeSync` on known single-threaded wasm targets (`wasm32-unknown-unknown`, `wasm32v1-none`, `wasm32-unknown-emscripten`, `wasm32-wasip2`) built without `atomics`
  - Safe for libraries to enable; threaded builds keep `Send`/`Sync`
- `async_trait` feature: `#[maybe_send_sync::async_trait]` applies `#[async_trait]` or `#[async_trait(?Send)]` to match the mode
  - Adds the `maybe_send_sync_macros` proc-macro crate
- `cfg_send!` and `cfg_not_send!` macros that keep their contents only in the matching mode
- Platform support table in the docs, checked per target in CI

## [0.1.1](https://github.com/LDeakin/maybe_send_sync/releases/tag/v0.1.1) - 2026-11-28

### Added
- Publish releases to crates.io via trusted publishing

## [0.1.0](https://github.com/LDeakin/maybe_send_sync/releases/tag/v0.1.0) - 2026-11-28

### Added
- `MaybeSend` and `MaybeSync` marker traits
  - Aliases for `Send` and `Sync` by default
  - No-op marker traits implemented for every type with the `not_send` feature
