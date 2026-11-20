# Spec 26: Atualizar Joaju para 0.2.0-dev.139 e Expurgar Path Relativo

## Contexto e Motivação
Na esteira da execução de CI no runner Forgejo, os jobs executam em containers Docker isolados (`/workspace/lumen/<repo>`). O repositório irmão `joaju` não existe no container do `mandu-mobile`.
A presença de `path = "../joaju"` em `Cargo.toml` faz com que o `cargo` falhe imediatamente ao inspecionar o manifesto local antes de consultar o registry `gambi`.

Adicionalmente, a versão oficial de `joaju` contendo `ReferenceSource` e suporte a compilação foi publicada sob `0.2.0-dev.139` no registry `gambi`.

## Árvore de Decisão
- **Alternativa A (Descartada):** Clonar `joaju` no workflow da CI do `mandu-mobile`.
  - *Problema:* Aumenta complexidade do pipeline, cria acoplamento entre repositórios e mascara problemas de empacotamento das crates publicadas.
- **Alternativa B (Descartada):** Vendoring do código fonte de `joaju` em subpasta.
  - *Problema:* Código duplicado, risco de divergência e manutenção custosa para Natasha.
- **Alternativa Escolhida:** Consumir exclusivamente a versão canônica `joaju = { version = "=0.2.0-dev.139", registry = "gambi", default-features = false }` disponibilizada no sparse registry `gambi`, sem qualquer `path` relativo local.

## Plano de Execução
1. Atualizar `Cargo.toml` para `joaju = { version = "=0.2.0-dev.139", registry = "gambi", default-features = false }`.
2. Atualizar `Cargo.lock` contra o sparse registry `gambi`.
3. Validar compilação e suíte de testes existente (`tests/mobile_citation_and_pipeline_spec.rs`).
4. Incluir metadados de content-type e cache-control no upload de APK no workflow da CI.
