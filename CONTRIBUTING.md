# Contribuer

La contribution la plus utile est une tournure qui manque : écrivez la phrase que vous auriez voulu
utiliser et ce qu'elle devrait produire.

1. Ajoutez un test dans `crates/littera-langue/tests/lecture.rs` et voyez-le échouer.
2. Apprenez la tournure à `crates/littera-langue/src/tournures.rs`.
3. Complétez `docs/tournures.md`.
4. Lancez `cargo test`. Après une modification de `ui/` : `npm ci && npm run build` et ajoutez `ui/dist`.

Commits au format Conventional Commits.
