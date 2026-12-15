# Matriz de cobertura conductual

Proyecto: **Bot de Truco Argentino 1vs1 por turnos**.  
Fuente: comportamientos y decisiones expresados en `README.md`, `docs/arquitectura.md` y en el estado actual del código.

La matriz vincula cada comportamiento importante con una prueba real o con evidencia verificable.  
Los elementos marcados como **[PENDIENTE]** son brechas a completar antes de la entrega final.

---

## 1. Motor / dominio

| ID | Comportamiento / regla | Preparación y acción | Resultado esperado | Test o evidencia | Estado |
|---|---|---|---|---|---|
| D-01 | El dominio es independiente de Discord | Revisar imports de `src/modelos/` | No aparecen Poise, Tokio ni Serenity en `modelos/` | Inspección de `src/modelos/*.rs` | ✅ |
| D-02 | El motor se prueba sin token ni red | Ejecutar `cargo test --workspace` | Los tests del dominio pasan sin `.env` ni conexión | `cargo test --workspace` | ✅ |
| D-03 | `Carta` tiene palos y números válidos | Construir cartas de la baraja | Se aceptan 1-7,10-11-12; se rechazan 8 y 9 | `src/modelos/carta.rs` (`tests::crear_una_carta_con_numero_invalido_provoca_panic`) | ✅ |
| D-04 | Jerarquía del Truco | Comparar cartas representativas | 1 Espada > 1 Basto > 7 Espada > 3 > 2 > 4 | `src/modelos/carta.rs` (`tests::get_fuerzas_de_las_cartas_son_las_esperadas`, `ancho_de_espada_vence_a_ancho_de_basto`, etc.) | ✅ |
| D-05 | Cartas del mismo grupo empatan | Comparar 3 de Espada vs 3 de Oro, etc. | Resultado `Parda` | `src/modelos/carta.rs` (`tests::test_casos_de_parda`) | ✅ |
| D-06 | Mazo tiene 40 cartas y no se repiten | Construir `Mazo::new()` | 40 cartas únicas | `src/modelos/mazo.rs` (`tests::new_crea_40_cartas`, `tests::new_crea_cartas_distintas`) | ✅ |
| D-07 | Reparto entrega tres cartas a cada jugador | Repartir 3 cartas a `Jugador` | La mano queda con 3 slots | `src/modelos/jugador.rs` (`tests::test_repartir_cartas`) | ✅ |
| D-08 | Reparto inválido no altera la mano | Repartir 2 y 4 cartas | Retorna error; mano permanece vacía | `src/modelos/jugador.rs` (`tests::test_repartir_menos_de_3_cartas_retorna_error`, `tests::test_repartir_mas_de_3_cartas_retorna_error`) | ✅ |
| D-09 | Partida inicia y cambia de estado | Ejecutar `AccionPartida::Iniciar` | `Esperando` → `EnJuego`; ronda 1 | `src/modelos/partida.rs` (`tests::iniciar_partida_cambia_estado_de_partida`, `tests::iniciar_partida_inicia_en_ronda_1`) | ✅ |
| D-10 | No se puede iniciar dos veces | Iniciar una partida ya iniciada | Error; estado intacto | `src/modelos/partida.rs` (`tests::iniciar_partida_ya_iniciada_retorna_error`) | ✅ |
| D-11 | Solo se puede jugar si la partida está en juego | Jugar antes de iniciar | Error | `src/modelos/partida.rs` (`tests::jugar_carta_con_partida_no_iniciada_retorna_error`) | ✅ |
| D-12 | Se respeta el turno | Jugar fuera de turno | Error "No es el turno de este jugador" | `src/modelos/partida.rs` (`tests::jugar_carta_por_jugador_que_no_corresponde_retorna_error`) | ✅ |
| D-13 | Una carta no se juega dos veces en la misma baza | Jugar dos veces en la misma baza | Error "El jugador ya jugó su carta" | `src/modelos/partida.rs` (`tests::jugar_carta_por_jugador_que_ya_jugo_su_carta_retorna_error`) | ✅ |
| D-14 | Se resuelve baza con ganador | Dos cartas, una más fuerte | Se guarda `ResultadoBaza::Ganada` | `src/modelos/partida.rs` (`tests::determinar_ganador_baza_gana_jugador1_retorna_ganador_jugador1`, `...jugador2...`) | ✅ |
| D-15 | Se resuelve parda | Dos cartas de igual fuerza | Se guarda `ResultadoBaza::Parda` | `src/modelos/partida.rs` (`tests::determinar_ganador_baza_es_parda_retorna_parda`) | ✅ |
| D-16 | Dos bazas ganadas por el mismo jugador | J1 gana primera y segunda | Gana la mano J1 | `src/modelos/partida.rs` (`tests::determinar_ganador_ronda_jugador1_gana_las_dos_primeras_retorna_jugador1`) | ✅ |
| D-17 | Primera ganada y segunda parda | J1 gana primera; segunda parda | Gana la mano J1 | `src/modelos/partida.rs` (`tests::determinar_ganador_ronda_jugador1_gana_la_primera_y_la_segunda_es_parda_retorna_jugador1`) | ✅ |
| D-18 | Primera parda y segunda ganada | Primera parda; J1 gana segunda | Gana la mano J1 | `src/modelos/partida.rs` (`tests::determinar_ganador_ronda_primera_parda_y_jugador1_gana_la_segunda_retorna_jugador1`) | ✅ |
| D-19 | Dos primeras pardas | Primera y segunda pardas | Gana el jugador mano | `src/modelos/partida.rs` (`tests::determinar_ganador_ronda_dos_primeras_pardas_retorna_jugador_mano`) | ✅ |
| D-20 | 1-1 y tercera baza | J1 gana primera, J2 segunda, J1 tercera | Gana J1 | `src/modelos/partida.rs` (`tests::determinar_ganador_ronda_jugador1_gana_primera_y_tercera_retorna_jugador1`) | ✅ |
| D-21 | 1-1 y tercera parda | J1 gana primera, J2 segunda, tercera parda | Gana quien ganó la primera (J1) | `src/modelos/partida.rs` (`tests::determinar_ganador_ronda_jugador1_gana_primera_segunda_jugador2_y_tercera_es_parda_retorna_jugador1`) | ✅ |
| D-22 | Puntaje y fin de partida | Un jugador alcanza 15 puntos | Se declara ganador y estado `Finalizada` | `src/modelos/partida.rs` (`tests::determinar_ganador_partida_cuando_jugador1_alcanza_puntos_necesarios_retorna_jugador1`, `tests::ejecutar_al_finalizar_partida_retorna_partida_finalizada_con_ganador`) | ✅ |
| D-23 | Acciones inválidas no alteran el estado observable | Jugar fuera de turno / ya jugada | Estado y bazas sin cambios | Tests de validación de `partida.rs` | ✅ |

---

## 2. Sala / comandos / Discord

| ID | Comportamiento / regla | Preparación y acción | Resultado esperado | Test o evidencia | Estado |
|---|---|---|---|---|---|
| C-01 | `/ping` responde | Ejecutar `/ping` en servidor de desarrollo | Bot responde "Pong!" | `src/commands.rs` (`ping`) | ✅ |
| C-02 | Comandos de ejemplo `/push`/`/pop` funcionan | Ejecutar push y pop | Estado por usuario se modifica y se responde | `src/commands.rs` (`push`, `pop`) | ✅ |
| C-03 | Existe el grupo `/truco` con los comandos del TP | Revisar comandos registrados | `crear`, `unirse`, `iniciar`, `mano`, `jugar`, `cantar`, `responder`, `estado`, `abandonar`, `cancelar` | `src/main.rs` (registro de comandos) | **[PENDIENTE]** |
| C-04 | Crear sala en el canal | `/truco crear` | Sala creada con `ChannelId` como clave | Test/integración | **[PENDIENTE]** |
| C-05 | Impedir segunda sala en el mismo canal | Crear dos salas en el mismo canal | Segunda rechazada | Test/integración | **[PENDIENTE]** |
| C-06 | Unirse solo el segundo jugador | Creador y otro usuario intentan unirse | Auto-unirse rechazado; tercero rechazado | Test/integración | **[PENDIENTE]** |
| C-07 | Iniciar solo el creador con sala completa | No creador y creador intentan iniciar | Solo creador puede iniciar | Test/integración | **[PENDIENTE]** |
| C-08 | Jugar por slot `1|2|3` | `/truco jugar carta:<slot>` | Se juega la carta del slot indicado | Test/integración + dominio | **[PENDIENTE]** |
| C-09 | Consultar mano | `/truco mano` | Respuesta efímera con cartas propias | Test/integración (Poise `ephemeral: true`) | **[PENDIENTE]** |
| C-10 | Cantar Truco/Retruco/Vale Cuatro | `/truco cantar tipo:...` | Se bloquean jugadas hasta responder | Test de dominio + integración | **[PENDIENTE]** |
| C-11 | Responder `quiero` / `no_quiero` | `/truco responder decision:...` | Se actualiza apuesta/puntaje o termina mano | Test de dominio | **[PENDIENTE]** |
| C-12 | Estado público sin cartas ocultas | `/truco estado` | Muestra jugadores, puntos, turno, valor, cartas jugadas; no cartas privadas | Test de vista | **[PENDIENTE]** |
| C-13 | Abandonar / cancelar | `/truco abandonar`, `/truco cancelar` | Finaliza partida o elimina sala según rol | Test/integración | **[PENDIENTE]** |

---

## 3. Concurrencia / async / lock

| ID | Comportamiento / regla | Preparación y acción | Resultado esperado | Test o evidencia | Estado |
|---|---|---|---|---|---|
| A-01 | Estado compartido por `Arc<Mutex<...>>` | Revisar `Data` en `main.rs` | Estado accesible desde handlers concurrentes | `src/main.rs` (`MemoryMap`, `Data`) | ✅ |
| A-02 | El lock se libera antes de `.await` | Revisar `push`/`pop` | Los bloques con `lock()` terminan antes de `ctx.reply(...).await` | `src/commands.rs` (`push`, `pop`) | ✅ |
| A-03 | Clave del repositorio por canal | Revisar mapa de partidas | Debe ser `ChannelId -> Partida` | `README.md`, `docs/arquitectura.md` (decisión); código **[PENDIENTE]** | Parcial |
| A-04 | Partidas simultáneas en canales distintos | Crear partidas en dos canales | Estados independientes | Test/integración | **[PENDIENTE]** |
| A-05 | Acción repetida o fuera de turno no corrompe el estado | Repetir comando inválido | Error y estado previo conservado | Tests de dominio + integración | Parcial |
| A-06 | Apagado graceful | Enviar `CTRL+C` | El bot detiene shards y tareas | `src/main.rs` (`ctrl_c`, `shutdown_all`) | ✅ |

---

## 4. Privacidad

| ID | Comportamiento / regla | Preparación y acción | Resultado esperado | Test o evidencia | Estado |
|---|---|---|---|---|---|
| P-01 | Mano privada | `/truco mano` | Solo el dueño ve sus cartas | Decisión en `README.md`/`docs/arquitectura.md`; implementación **[PENDIENTE]** | Parcial |
| P-02 | Reparto privado | Iniciar partida | El canal ve aviso sin cartas; cada jugador recibe las suyas en privado | Test de vistas **[PENDIENTE]** | **[PENDIENTE]** |
| P-03 | Estado público filtra cartas | `/truco estado` | No se exponen cartas no jugadas | Test de vista **[PENDIENTE]** | **[PENDIENTE]** |
| P-04 | Errores sin filtrar información privada | Acción inválida | Mensaje tipo "No es tu turno", sin cartas del rival | Test/integración **[PENDIENTE]** | **[PENDIENTE]** |

---

## 5. Calidad y entrega

| ID | Comportamiento / regla | Preparación y acción | Resultado esperado | Test o evidencia | Estado |
|---|---|---|---|---|---|
| Q-01 | Formato | `cargo fmt --check` | Sin diferencias | Comando de verificación | Verificar |
| Q-02 | Linter | `cargo clippy --workspace -- -D warnings` | Sin warnings | Comando de verificación | Verificar |
| Q-03 | Tests | `cargo test --workspace` | Todos los tests pasan | Comando de verificación | Verificar |
| Q-04 | Dependencias justificadas | Revisar `Cargo.toml` vs `src/` | Todas se usan o están justificadas | Revisión | Parcial |
| Q-05 | Documentación de plantilla | README | URL + commit/tag de la plantilla | READMEActualmente **[COMPLETAR]** | **[PENDIENTE]** |
| Q-06 | Configuración segura | `.env.example`, `.gitignore` | Sin token real; `.env` ignorado | Archivos creados | ✅ |
| Q-07 | Matriz de cobertura | Este archivo | Cada comportamiento obligatorio tiene fila | `docs/matriz_de_pruebas.md` | ✅ |

---

## 6. Resumen

Cubierto por tests/evidencia actual:

- Jerarquía y comparación de cartas.
- Mazo de 40 cartas y reparto válido/inválido.
- Inicio/estado de partida y validaciones de turno/jugada.
- Resolución de bazas y todos los casos principales de parda del README.
- Puntaje/finalización a 15 en el dominio.
- `/ping` y patrón de lock antes de `.await` en comandos de ejemplo.
- Configuración segura: `.env.example` y `.gitignore`.

Pendiente crítico para el MVP del TP:

- Grupo completo `/truco` y estado por `ChannelId`.
- Conexión handler → dominio.
- Cantos (Truco/Retruco/Vale Cuatro) y su protocolo.
- Juego por slots `1|2|3`.
- Vistas privadas/efímeras y estado público sin filtrar.
- Abandono/cancelación.
- Completar Q-01/Q-02/Q-03 y datos de plantilla (Q-05).
