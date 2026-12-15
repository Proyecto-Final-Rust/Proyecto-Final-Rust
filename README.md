# 🃏 Bot de Truco Argentino — Discord (Rust)

> Árbitro automatizado para partidas de **Truco Argentino 1vs1 por turnos**, desarrollado en Rust para el **Seminario de Rust 2026**.  
> El bot gestiona el flujo completo del juego, valida jugadas y cantos, y asigna puntajes sin alterar el estado ante acciones inválidas.

[![Rust](https://img.shields.io/badge/Rust-1.85+-orange?logo=rust)](https://www.rust-lang.org/)
[![Tokio](https://img.shields.io/badge/Tokio-async-blue)](https://tokio.rs/)
[![Poise](https://img.shields.io/badge/Poise-Discord%20Framework-purple)](https://poise.rs/)
[![Serenity](https://img.shields.io/badge/Serenity-Discord%20API-green)](https://serenity.rs/)

---

## 📑 Tabla de contenidos

- [Acerca del proyecto](#acerca-del-proyecto)
- [Objetivos](#objetivos)
- [Características](#características)
- [Documentación](#documentación)
- [Stack tecnológico](#stack-tecnológico)
- [Instalación](#instalación)
- [Uso](#uso)
- [Pruebas](#pruebas)
- [Roadmap / Cronograma](#roadmap--cronograma)
- [Contribución](#contribución)
- [Licencia](#licencia)
- [Autores](#autores)
- [Referencias](#referencias)

---

## 🎯 Acerca del proyecto

El presente proyecto consiste en el desarrollo de un **bot de Discord programado en Rust** que actúa como árbitro automatizado para partidas de Truco Argentino en modalidad **1vs1 por turnos**.

El bot debe ser capaz de:

1. Recibir intenciones de juego de los usuarios mediante **slash commands** de Discord.
2. Validar que cada jugada respete las reglas del turno y del estado actual de la partida.
3. Procesar cantos (`Truco`, `Retruco`, `Vale Cuatro`) y responder con aceptación, rechazo o contraoferta.
4. Llevar el marcador y declarar al ganador de la partida.
5. Mantener el estado de la partida **aislado de la infraestructura de red** (capa de Discord).

---

## 🎯 Objetivos

### Objetivo general
Construir un motor de juego de Truco Argentino 1vs1 en Rust, expuesto como bot de Discord, que garantice la validez de las jugadas y la consistencia del puntaje bajo un modelo concurrente seguro.

### Objetivos específicos

- [x] Aplicar herramientas y paradigmas avanzados de Rust (`ownership`, `borrowing`, `lifetimes`, `async/await`).
- [x] Proveer una arquitectura aislada que separe la lógica de reglas del juego de la capa de comunicaciones de Discord.
- [ ] Garantizar concurrencia entre partidas simultáneas sin carreras de datos ni deadlocks.
- [x] Implementar pruebas unitarias sobre el motor de juego de forma independiente de Discord.
- [x] Documentar decisiones de diseño y fundamentos técnicos.

---

## ✨ Características

| Característica | Descripción |
|---|---|
| 🎴 **Partidas 1vs1** | Dos jugadores compiten por alcanzar el puntaje objetivo (15 puntos). |
| ⚖️ **Árbitro automático** | Valida jugadas, turnos y asignación de puntajes. |
| 📢 **Cantos válidos** | Truco, Retruco, Vale Cuatro. |
| 🔒 **Mano privada** | Las cartas se envían por respuesta efímera; solo el dueño las ve. |
| ⚡ **Concurrencia** | Varias partidas simultáneas en diferentes canales sin bloqueos. |
| 🧱 **Dominio puro** | Las reglas del juego no dependen de Discord ni de Tokio. |

---

## 📚 Documentación

La documentación técnica del proyecto está organizada en `docs/`:

- [Arquitectura](./docs/arquitectura.md): principio de diseño, capas, modelo de datos, flujo de vida de la partida, concurrencia/lock, privacidad y decisiones técnicas.
- [Matriz de cobertura conductual](./docs/matriz_de_pruebas.md): relación entre comportamientos requeridos y tests/evidencia.
- [Dependencias](./docs/dependencias.md): dependencias declaradas, uso observado y acciones sugeridas.

---

## 🚀 Instalación

### Prerrequisitos
- [Rust toolchain](https://rustup.rs/) (1.85 o superior)
- Cuenta de Discord y una aplicación en el [Discord Developer Portal](https://discord.com/developers/applications)
- Token del bot y ID de la aplicación

### Pasos

```bash
# 1. Clonar el repositorio
git clone https://github.com/TU-USUARIO/bot-truco-rust.git
cd bot-truco-rust

# 2. Configurar variables de entorno
cp .env.example .env
# Editar .env con un DISCORD_TOKEN y APPLICATION_ID 

# 3. Compilar
cargo build --release

# 4. Ejecutar
cargo run
```

---

## 🎮 Uso

El bot se controla mediante **slash commands** en Discord:

| Comando | Descripción | Visibilidad |
|---|---|---|
| `/truco crear` | Crea una nueva partida en el canal | Pública |
| `/truco unirse` | Se une a la partida como segundo jugador | Pública |
| `/truco iniciar` | Inicia la partida (solo el creador) | Pública |
| `/truco jugar carta:<1\|2\|3>` | Juega una carta por su slot en su turno | Pública |
| `/truco mano` | Muestra tus cartas (solo tú las ves) | **Efímera** |
| `/truco cantar tipo:<truco\|retruco\|vale_cuatro>` | Canta Truco, Retruco o Vale Cuatro | Pública |
| `/truco responder decision:<quiero\|no_quiero>` | Responde al canto pendiente | Pública |
| `/truco estado` | Muestra el marcador y estado público de la partida | Pública |
| `/truco abandonar` | Abandona la partida activa | Pública |
| `/truco cancelar` | Cancela la sala sin iniciar (solo el creador) | Pública |

> **[PENDIENTE]:** Registrar los comandos en la API de Discord (`/commands` globales o de guild) al iniciar el bot.

---

## 🧪 Pruebas

```bash
# Ejecutar todas las pruebas unitarias del motor
cargo test

# Ejecutar pruebas con salida detallada
cargo test -- --nocapture

# Verificar lints con Clippy
cargo clippy -- -D warnings
```

**Estrategia de pruebas:**

| Tipo | Alcance |
|---|---|
| Unitarias | Validar reglas, jugadas, cantos y puntaje del motor de dominio |
| Integración | Flujo completo de una partida simulada |
| Concurrencia | Varias partidas simultáneas sin data races |

---

## 🗺️ Roadmap / Cronograma

| Hito | Descripción | Estado |
|---|---|---|
| H0 | Documentación y presentación | En proceso |
| H1 | Motor de dominio (reglas, validación, puntaje) | Implementado |
| H2 | Adaptador Discord (Poise + Serenity) | En proceso |
| H3 | Pruebas unitarias e integración | Implementado |
| H4 | Integración final y despliegue del bot | - |

### Trabajos futuros
- [ ] Soporte para partidas en parejas (2vs2).
- [ ] Sistema de ranking y estadísticas por usuario.
- [ ] Componentes interactivos de Discord (botones, menús).
- [ ] Persistencia de partidas en base de datos.

---

## 🤝 Contribución

1. Fork el repositorio.
2. Crea una rama para tu característica (`git checkout -b feature/nombre`).
3. Commit tus cambios (`git commit -m 'feat: agregar algo'`).
4. Push a la rama (`git push origin feature/nombre`).
5. Abre un Pull Request.

---

## 📄 Licencia

Este proyecto está bajo la Licencia GPLv3.

---

## 👥 Autores

- **Ezequiel**
- **Teo Vázquez**
- **Mateo Cocimano**

*Proyecto final — Seminario de Rust 2026*

---

## 📚 Referencias

- [El libro de Rust (español)](https://book.rustlang-es.org/)
- [Tokio documentation](https://docs.rs/tokio/latest/tokio/)
- [Poise - Rust](https://poise.rs/)
- [Serenity](https://serenity.rs/)

---
