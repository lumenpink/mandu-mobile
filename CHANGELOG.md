# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Fixed
- Injeção de namespace e varredura recursiva de build.gradle.kts para in.twolp.mandu (closes #4).
- Suporte a empacotamento multi-alvo (aarch64 e x86_64) com identificador canônico in.twolp.mandu (closes #3).
- Resolução do caminho da raiz do repositório em `scripts/package-apk.sh` no modo standalone.
- Injeção de credenciais explícitas de contêiner no fluxo de CI do Forgejo Actions.

### Added
- Inicialização do repositório em conformidade com o padrão GOST.
