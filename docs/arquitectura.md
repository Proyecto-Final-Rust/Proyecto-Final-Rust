# Documento sobre la arquitectura

Proyecto: **Bot de Truco Argentino 1vs1 por turnos (Discord / Rust)**  
Seminario de Rust 2026.

---

## 1. Principio de diseño

El proyecto aplica **arquitectura de dominio aislado**:

- El **motor de juego** contiene las reglas del Truco, la validación de jugadas y el cálculo de puntaje.
- La **capa de Discord** recibe slash commands y presenta respuestas públicas o efímeras.
- El dominio no depende de Poise, Serenity, Tokio ni de la API de Discord.
- Si la plataforma cambiara (terminal, web, HTTP), las reglas del Truco deberían seguir funcionando igual.

> Idea rectora del TP: Discord es la puerta de entrada; el motor es la casa.

---

## 2. Capas del sistema

| Capa | Responsabilidad | Depende de |
|---|---|---|
| **Presentación / Adaptador Discord** | Slash commands, interacciones de Poise, respuestas públicas/efímeras, eventos de Discord | Poise, Serenity |
| **Aplicación / Orquestación** | Orquestación de partidas, estado compartido, traducción de comandos a acciones del dominio | Tokio |
| **Dominio** | Reglas del Truco, validación de jugadas/cantos, transiciones de estado, puntaje | Ninguna (lógica pura de Rust) |

La capa de dominio se concentra en `src/modelos/`.

---

## 3. Modelo de dominio

Entidades principales según el README:

```text
Jugador
  - id: UserId
  - nombre: String
  - puntos: u8
  - mano: Vec<Carta>

Carta
  - palo: Palo (Espada, Basto, Copa, Oro)
  - numero: Numero (1..=12)

Partida
  - id: ChannelId            ← clave del repositorio (canal, no usuario)
  - jugadores: [Jugador; 2]
  - estado: EstadoPartida    (Esperando, EnJuego, Finalizada)
  - turno_actual: UserId
  - envido_cantado: bool
  - truco_nivel: NivelTruco  (Ninguno, Truco, Retruco, ValeCuatro)
  - puntaje: [u8; 2]
  - ganador: Option<UserId>
```

Relaciones:

- Una `Partida` tiene exactamente dos `Jugador`.
- Cada `Jugador` recibe una mano de tres cartas.
- El estado (`EstadoPartida`) transita según jugadas y cantos válidos.
- La clave del repositorio de partidas es el **canal** (`ChannelId`), no el usuario.

---

## 4. Flujo de vida de una partida

**Red de Petri del Flujo Basico (Sin considerar las condiciones de finalizacion de la partida)**

<p align="center">
  <img src="./resources/petri1.png" alt="Diagrama de flujo basico de una partida">
</p>

**Secuencia resumida:**

1. **Creación:** `/truco crear` en un canal crea una sala con `channel_id` como clave.
2. **Aceptación / unión:** el oponente acepta o se une; se reparten tres cartas a cada jugador.
3. **Mano privada:** las cartas se envían por mensaje efímero; solo el dueño las ve.
4. **Jugadas por turno:** el árbitro valida pertenencia de la carta y turno.
5. **Cantos:** se pueden cantar Truco, Retruco y Vale Cuatro (según el alcance del TP; el README también menciona Envido/Real Envido/Falta Envido como funcionalidad general).
6. **Liquidación de ronda:** se determina quién gana la mano y se actualizan puntos.
7. **Fin de partida:** al alcanzar el objetivo de 15 puntos se declara ganador y se limpia el estado del canal.

---

## 5. Estado compartido y concurrencia

El bot debe atender múltiples interacciones concurrentes con Tokio:

- `Arc<T>` permite compartir propiedad entre tareas.
- `Mutex<T>` garantiza exclusión mutua sobre el estado.
- `RwLock<T>` permitiría múltiples lectores o un único escritor.

La decisión documentada es usar estado compartido protegido por `Arc<Mutex<...>>`, porque:

- varias partidas pueden existir en canales distintos;
- una sola tarea debe mutar el estado de una partida por vez;
- se evitan carreras de datos;
- se serializan las transiciones sobre la misma partida.

### Regla crítica del lock

No se debe mantener un `MutexGuard` vivo durante un `.await` de respuesta:

```rust
// Incorrecto
let guard = estado.lock().await;
ctx.reply("hola").await; // lock todavía vivo

// Correcto
{
    let guard = estado.lock().await;
    // usar/mutar el estado protegido
} // guard liberado

ctx.reply("hola").await;
```

Motivo: si se mantiene el lock mientras se espera la red, se bloquean otras tareas y se pierde concurrencia (o se generan deadlocks lógicos).

---

## 6. Flujo técnico de una interacción

### Responsabilidades de Tokio / Poise

| Elemento | Responsabilidad |
|---|---|
| `#[tokio::main]` | Punto de entrada que inicia el runtime de Tokio. |
| `async fn` | Declara una función asíncrona que retorna un `Future`. |
| `#[poise::command]` | Registra un slash command y conecta la interacción de Discord con el handler. |

Ciclo de una interacción según el README:

```text
Usuario invoca comando
  → Discord envía interacción
  → Serenity recibe el evento
  → Poise despacha el handler async
  → el handler accede al estado compartido
  → el dominio valida y aplica la transición
  → se libera el lock
  → el handler responde (pública/efímera)
  → Discord entrega la respuesta
```

Flujo esperado para comandos del juego:

```text
recibir comando
  → traducir a intención tipada
  → tomar lock del mapa de partidas
  → ejecutar transición síncrona del dominio
  → capturar salidas públicas/privadas o error
  → liberar lock
  → responder con await según visibilidad
```

---

## 7. Privacidad de la mano

`/truco mano` debe usar respuesta **efímera** (`ephemeral: true`) porque:

- las cartas no jugadas son información privada;
- ningún rival ni espectador del canal debe verlas;
- Poise distingue respuestas públicas (`ephemeral: false`) de privadas.

Reglas basicas:

- Las cartas repartidas y no jugadas son privadas.
- Las cartas jugadas pasan a ser públicas.
- El estado público no debe filtrar cartas ocultas.

---

## 8. Clave del repositorio: canal, no usuario

La clave correcta es `channel_id` porque:

- una partida ocurre en un canal específico;
- dos usuarios pueden jugar en canales distintos al mismo tiempo;
- un mismo usuario puede tener partidas activas en varios canales;
- el canal representa la mesa compartida.

Por eso el repositorio de juego debe indexarse por `ChannelId`, no por `UserId`.

---

## 9. Decisiones técnicas justificadas

### ¿Por qué Rust?
Seguridad de memoria en tiempo de compilación (sin GC), concurrencia sin miedo (`fearless concurrency`) y rendimiento nativo vía LLVM.

### ¿Por qué Discord como medio principal?
API de interacciones (Slash Commands) robusta, autenticación nativa de usuarios, respuestas públicas y efímeras, y amplio ecosistema en Rust.

### ¿Qué responsabilidad cumplen `#[tokio::main]`, `async fn` y `#[poise::command]`?

| Elemento | Responsabilidad |
|---|---|
| `#[tokio::main]` | Punto de entrada que inicia el runtime de Tokio. |
| `async fn` | Declara una función asíncrona que retorna un `Future`. |
| `#[poise::command]` | Registra un slash command y conecta la interacción de Discord con el handler. |

**Ciclo de una interacción:** usuario invoca comando → Discord envía interacción → Serenity recibe el evento → Poise dispacha al `async fn` → el handler accede al estado compartido y responde → Discord entrega la respuesta.

### ¿Qué son `Arc`, `Mutex` y `RwLock`?
- `Arc<T>`: puntero compartido con conteo atómico de referencias (propiedad compartida entre tareas).
- `Mutex<T>`: exclusión mutua; solo una tarea accede a `T` a la vez.
- `RwLock<T>`: múltiples lectores concurrentes o un solo escritor.

### ¿Por qué el estado compartido necesita `Arc` y `Mutex`?
El estado del bot es accesible desde múltiples tareas de Tokio concurrentes. `Arc` permite compartir la propiedad; `Mutex` garantiza que solo una tarea mute el estado a la vez, evitando carreras de datos.

### ¿Por qué es incorrecto mantener un `MutexGuard` vivo durante un `.await`?
El `MutexGuard` mantiene el bloqueo mientras está vivo. Si se hace `.await` dentro de su scope, el hilo cede el control **todavía sosteniendo el lock**, bloqueando a otras tareas y provocando deadlocks o pérdida de concurrencia.  
**Solución:** liberar el guard antes del `.await` (bloque `{ }` o `drop(guard)`).

```rust
// ❌ Incorrecto
let guard = estado.lock().await;
ctx.reply("hola").await; // se mantiene el lock durante el await

// ✅ Correcto
{
    let guard = estado.lock().await;
    // usar datos protegidos
} // guard se libera aquí
ctx.reply("hola").await;
```

### ¿Por qué `/truco mano` debe usar respuesta efímera?
Para no exponer las cartas del jugador a otros participantes del canal. Poise distingue respuestas públicas (`ephemeral: false`) de efímeras (`ephemeral: true`).

### ¿Por qué la clave del repositorio de juego es el canal y no el usuario?
Una partida ocurre en un canal específico. Dos usuarios pueden jugar en canales distintos simultáneamente, y un mismo usuario puede tener partidas activas en varios canales. Por tanto, `channel_id` es la clave correcta.

### ¿Cómo se realizan las pruebas unitarias?
- **Motor de juego:** pruebas con `#[cfg(test)]` que instancian `Partida`, aplican jugadas y verifican estados, sin red ni Discord.
- **Integración:** flujo completo de una partida simulada con mocks del contexto de Poise.
- **Concurrencia:** múltiples tareas ejecutando partidas simultáneas y verificando ausencia de data races.

---
