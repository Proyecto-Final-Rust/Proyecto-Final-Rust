# Nota de dependencias

| Dependencia | Versión declarada | Uso observado | Decisión sugerida |
|---|---:|---|---|
| `dotenvy` | 0.15.7 | `src/main.rs` carga variables de entorno desde `.env` | Conservar y justificar: configuración local del token |
| `poise` | 0.6.2 | `src/main.rs`, `src/commands.rs`: framework de slash commands | Conservar: es el framework exigido por el TP |
| `rand` | 0.10.3 | `src/modelos/mazo.rs`: barajado del mazo | Conservar: baraja aleatoria de 40 cartas |
| `serde` | 1.0.229 | Derives en `Pila` (`src/main.rs`); no se observa serialización de dominio | Revisar: conservar solo si se usará serialización/persistencia; si no, remover |
| `serde-saphyr` | 1.0.1 | No se observa uso en `src/` | Remover o justificar explícitamente |
| `serde_json` | 1.0.151 | No se observa uso en `src/` | Remover o justificar explícitamente |
| `tokio` | 1.53.1 | `#[tokio::main]`, `tokio::spawn`, `tokio::signal::ctrl_c()` en `src/main.rs` | Conservar: runtime async y apagado graceful |

Transitivas/directas relevantes:

- `serenity` se usa a través de `poise::serenity_prelude` para `GatewayIntents`, `ClientBuilder` y tipos como `UserId`.

---

## Stack tecnológico

### Origen de la plantilla

- Repositorio base: **https://codeberg.org/JoacoSlime/PoiseDiscordBotTemplate**
- Commit/tag utilizado: **Sobre la rama Main**

| Herramienta / Crate | Propósito |
|---|---|
| [Rust](https://www.rust-lang.org/) | Lenguaje de programación |
| [Tokio](https://tokio.rs/) | Runtime asíncrono basado en eventos |
| [Poise](https://poise.rs/) | Framework de comandos de Discord sobre Serenity |
| [Serenity](https://serenity.rs/) | Cliente de bajo nivel de la API de Discord |
| [Serde](https://serde.rs/) | Serialización / deserialización |
| [Clippy](https://rust-lang.github.io/rust-clippy/) | Linting de Rust |
| Cargo | Gestor de paquetes, compilación y pruebas |

---