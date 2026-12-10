use poise::serenity_prelude::{ChannelId, UserId};

use crate::modelos::{carta::{Carta, ResultadoComparacion, comparar_cartas}, jugador::Jugador, mazo::Mazo};

#[derive(PartialEq, Debug)]
pub enum EstadoPartida {
    Esperando,
    EnJuego,
    Finalizada
}

#[derive(Copy, Clone, Debug)]
pub enum ResultadoBaza {
    Ganada(JugadorId),
    Parda
}

#[derive(Debug)]
pub enum AccionPartida {
    Iniciar,
    JugarCarta {
        indice_jugador: JugadorId,
        carta: Carta,
    },
}

#[derive(Debug)]
pub enum ResultadoAccion {
    PartidaIniciada,
    CartaJugada,
    BazaCompletada,
    RondaFinalizada,
    PartidaFinalizada(JugadorId),
}

#[derive(Debug, PartialEq, Copy, Clone)]
pub enum JugadorId {
    Jugador1 = 0,
    Jugador2 = 1
}

#[derive(Debug, Copy, Clone, PartialEq)]
pub enum BazaActual {
    Primera = 0,
    Segunda = 1,
    Tercera = 2
}

#[derive(Debug)]
pub struct Partida {
    id: ChannelId,
    nro_ronda: u8,
    jugadores: [Jugador; 2],
    estado: EstadoPartida,
    mazo: Mazo,
    turno_actual: JugadorId,
    bazas: [[Option<Carta>; 2]; 3],
    resultados_baza: [Option<ResultadoBaza>; 3],
    baza_actual: BazaActual,
}

const PUNTOS_PARA_GANAR: u8 = 15;

impl BazaActual {
    fn siguiente(&self) -> Option<Self> {
        match self {
            Self::Primera => Some(Self::Segunda),
            Self::Segunda => Some(Self::Tercera),
            Self::Tercera => None,
        }
    }
}

impl JugadorId {
    fn siguiente(&self) -> Self {
        match self {
            Self::Jugador1 => Self::Jugador2,
            Self::Jugador2 => Self::Jugador1,
        }
    }
}

impl Partida {
    pub fn new(id: ChannelId, jugadores: [Jugador; 2]) -> Partida {
        return Partida {
            id,
            nro_ronda: 0,
            jugadores,
            estado: EstadoPartida::Esperando,
            mazo: Mazo::new(),
            turno_actual: JugadorId::Jugador1,
            bazas: [[None, None]; 3],
            resultados_baza: [None; 3],
            baza_actual: BazaActual::Primera,
        }
    }

    /// Devuelve el jugador que es mano actualmente en la partida
    ///
    /// Si la ronda es impar, será mano quien creo la partida,
    /// si es par, el jugador que se ha unido será mano
    fn jugador_mano(&self) -> JugadorId {
        if self.nro_ronda % 2 != 0 {
            JugadorId::Jugador1
        } else {
            JugadorId::Jugador2
        }
    }

    /// Inicia la partida
    /// Cambia el estado de `Esperando`, a `EnJuego`
    fn iniciar(&mut self) -> Result<(), String> {
        if self.estado != EstadoPartida::Esperando {
            return Err("La partida ya ha sido iniciada".to_string())
        }
        self.estado = EstadoPartida::EnJuego;
        self.iniciar_ronda()?;

        Ok(())
    }

    /// Inicia una nueva ronda
    fn iniciar_ronda(&mut self) -> Result<(), String> {
        self.nro_ronda += 1;
        self.mazo.reiniciar_y_barajar();

        self.repartir_cartas()?;

        self.bazas = [[None, None]; 3];
        self.resultados_baza = [None; 3];
        self.baza_actual = BazaActual::Primera;

        self.turno_actual = self.jugador_mano();

        Ok(())
    }

    /// Reparte tres cartas a cada jugador.
    fn repartir_cartas(&mut self) -> Result<(), String> {
        for jugador in &mut self.jugadores {
            let mut cartas = Vec::with_capacity(3);

            for _ in 0..3 {
                let carta = self.mazo
                    .tomar_carta()
                    .ok_or("No hay suficientes cartas en el mazo")?;

                cartas.push(carta);
            }

            jugador.repartir_cartas(cartas)?;
        }

        Ok(())
    }

    /// Recibe la carta jugada por un jugador y la almacena
    /// en la posición correspondiente de la baza actual
    ///
    /// # Returns
    /// Devuelve booleano determinando si la baza actual
    /// se completó, o devuelve un string como error
    /// si algo ha salido mal
    fn jugar_carta(
        &mut self,
        jugador_id: JugadorId,
        carta: Carta
    ) -> Result<bool, String> {
        if self.estado != EstadoPartida::EnJuego {
            return Err("La partida no está en juego".to_string());
        }

        if self.turno_actual != jugador_id {
            return Err("No es el turno de este jugador".to_string());
        }

        let baza = &mut self.bazas[self.baza_actual as usize];

        if baza[jugador_id as usize].is_some() {
            return Err("El jugador ya jugó su carta".to_string());
        }

        baza[jugador_id as usize] = Some(carta);

        let baza_completa = baza.iter().all(|c| c.is_some());

        if baza_completa {
            Ok(true)
        } else {
            self.turno_actual = self.turno_actual.siguiente();
            Ok(false)
        }
    }

    /// Compara las cartas de la baza actual y determina
    /// el resultado de la baza.
    fn determinar_ganador_baza(&mut self) -> Result<(), String> {
        let baza = &self.bazas[self.baza_actual as usize];

        let (Some(carta_0), Some(carta_1)) = (&baza[0], &baza[1]) else {
            return Err("La baza no está completa".to_string());
        };

        let resultado = comparar_cartas(carta_0, carta_1);

        self.resultados_baza[self.baza_actual as usize] = Some(match resultado {
            ResultadoComparacion::GanaPrimera => ResultadoBaza::Ganada(JugadorId::Jugador1),
            ResultadoComparacion::GanaSegunda => ResultadoBaza::Ganada(JugadorId::Jugador2),
            ResultadoComparacion::Parda => ResultadoBaza::Parda,
        });

        Ok(())
    }

    /// Se determina quién es el ganador de la ronda
    ///
    /// # Returns
    /// Some => Ganador de la ronda
    /// None => Aún no hay ganador
    fn determinar_ganador_ronda(&self) -> Option<JugadorId> {
        match self.resultados_baza {
            // Un jugador gana las dos primeras -> Gana la mano de juego; no se juega tercera baza.
            [Some(ResultadoBaza::Ganada(JugadorId::Jugador1)), Some(ResultadoBaza::Ganada(JugadorId::Jugador1)), None] => Some(JugadorId::Jugador1),
            [Some(ResultadoBaza::Ganada(JugadorId::Jugador2)), Some(ResultadoBaza::Ganada(JugadorId::Jugador2)), None] => Some(JugadorId::Jugador2),

            // Jugador A gana la primera y la segunda es parda -> Gana A.
            [Some(ResultadoBaza::Ganada(JugadorId::Jugador1)), Some(ResultadoBaza::Parda), None] => Some(JugadorId::Jugador1),
            [Some(ResultadoBaza::Ganada(JugadorId::Jugador2)), Some(ResultadoBaza::Parda), None] => Some(JugadorId::Jugador2),

            // Primera parda y jugador A gana la segunda -> Gana A.
            [Some(ResultadoBaza::Parda), Some(ResultadoBaza::Ganada(JugadorId::Jugador1)), None] => Some(JugadorId::Jugador1),
            [Some(ResultadoBaza::Parda), Some(ResultadoBaza::Ganada(JugadorId::Jugador2)), None] => Some(JugadorId::Jugador2),

            // Primera parda y segunda parda -> Gana el jugador mano de esa mano; no se juega tercera baza.
            [Some(ResultadoBaza::Parda), Some(ResultadoBaza::Parda), None] => {
                match self.jugador_mano() {
                    JugadorId::Jugador1 => Some(JugadorId::Jugador1),
                    JugadorId::Jugador2 => Some(JugadorId::Jugador2)
                }
            },

            // A gana la primera y B gana la segunda -> Gana quien ganó la tercera
            [Some(ResultadoBaza::Ganada(JugadorId::Jugador1)), Some(ResultadoBaza::Ganada(JugadorId::Jugador2)), Some(ResultadoBaza::Ganada(JugadorId::Jugador1))] => Some(JugadorId::Jugador1),
            [Some(ResultadoBaza::Ganada(JugadorId::Jugador1)), Some(ResultadoBaza::Ganada(JugadorId::Jugador2)), Some(ResultadoBaza::Ganada(JugadorId::Jugador2))] => Some(JugadorId::Jugador2),
            [Some(ResultadoBaza::Ganada(JugadorId::Jugador2)), Some(ResultadoBaza::Ganada(JugadorId::Jugador1)), Some(ResultadoBaza::Ganada(JugadorId::Jugador1))] => Some(JugadorId::Jugador1),
            [Some(ResultadoBaza::Ganada(JugadorId::Jugador2)), Some(ResultadoBaza::Ganada(JugadorId::Jugador1)), Some(ResultadoBaza::Ganada(JugadorId::Jugador2))] => Some(JugadorId::Jugador2),


            // A gana la primera, B gana la segunda y la tercera es parda -> Gana quien ganó la primera baza.
            [Some(ResultadoBaza::Ganada(JugadorId::Jugador1)), Some(ResultadoBaza::Ganada(JugadorId::Jugador2)), Some(ResultadoBaza::Parda)] => Some(JugadorId::Jugador1),
            [Some(ResultadoBaza::Ganada(JugadorId::Jugador2)), Some(ResultadoBaza::Ganada(JugadorId::Jugador1)), Some(ResultadoBaza::Parda)] => Some(JugadorId::Jugador2),

            // No se definió ganador, el juego continua
            _ => None
        }
    }

    // Avanza a la siguiente baza y determina qué jugador comienza
    fn avanzar_baza(&mut self) -> Result<(), String> {
        if self.resultados_baza[self.baza_actual as usize].is_none() {
            return Err("Aún no se ha resuelto la baza actual".to_string());
        }

        let Some(siguiente) = self.baza_actual.siguiente() else {
            return Err("No hay mas bazas disponibles".to_string());
        };

        match self.resultados_baza[self.baza_actual as usize] {
            Some(ResultadoBaza::Ganada(jugador_id)) => self.turno_actual = jugador_id,
            Some(ResultadoBaza::Parda) =>  self.turno_actual = self.jugador_mano(),
            None => {}
        };

        self.baza_actual = siguiente;

        Ok(())
    }

    // Determina el jugador ganador de la partida
    //
    // #Returns
    // - El ganador de la partida
    // - None si aún no se definió el ganador o si hay empate
    fn determinar_ganador_partida(&self) -> Option<JugadorId> {
        match (
            self.jugadores[0].puntos(),
            self.jugadores[1].puntos(),
        ) {
            (p1, p2) if p1 >= PUNTOS_PARA_GANAR && p1 > p2 => Some(JugadorId::Jugador1),
            (p1, p2) if p2 >= PUNTOS_PARA_GANAR && p2 > p1 => Some(JugadorId::Jugador2),
            _ => None,
        }
    }

    // Finalizar la ronda. Determina si un jugador alcanzó los puntos necesarios
    //
    // # Returns
    // Devuelve true si finalizó la partida,
    // false en caso contrario
    fn finalizar_ronda(&mut self, ganador: JugadorId) -> Option<JugadorId> {
        match ganador {
            JugadorId::Jugador1 => self.jugadores[0].sumar_puntos(1),
            JugadorId::Jugador2 => self.jugadores[1].sumar_puntos(1),
        };

        self.determinar_ganador_partida()
    }

    /// Función central que actua como punto de entrada para 
    /// todas las acciones de la partida
    pub fn ejecutar(
        &mut self,
        accion: AccionPartida,
    ) -> Result<ResultadoAccion, String> {

        match accion {
            AccionPartida::Iniciar => {
                self.iniciar()?;
                Ok(ResultadoAccion::PartidaIniciada)
            }

            AccionPartida::JugarCarta {
                indice_jugador,
                carta,
            } => {
                let baza_completa = self.jugar_carta(indice_jugador, carta)?;

                if !baza_completa {
                    return Ok(ResultadoAccion::CartaJugada);
                }

                self.determinar_ganador_baza()?;

                if let Some(ganador) = self.determinar_ganador_ronda() {
                    let ganador_partida = self.finalizar_ronda(ganador);

                    if let Some(ganador) = ganador_partida {
                        self.estado = EstadoPartida::Finalizada;
                        return Ok(ResultadoAccion::PartidaFinalizada(ganador));
                    }

                    self.iniciar_ronda()?;

                    return Ok(ResultadoAccion::RondaFinalizada);
                }

                self.avanzar_baza()?;

                Ok(ResultadoAccion::BazaCompletada)
            }
        }
    }
}


#[cfg(test)]
mod tests {
    use crate::modelos::carta::Palo;

use super::*;

    fn crear_partida() -> Partida {
        let jugador1 = Jugador::new(UserId::new(1), "Jugador1".to_string());
        let jugador2 = Jugador::new(UserId::new(2), "Jugador2".to_string());

        Partida::new(
            ChannelId::new(123),
            [jugador1, jugador2],
        )
    }

    #[test]
    fn ronda_es_par_retorna_jugador2_como_mano() {
        let p = crear_partida();

        assert_eq!(p.nro_ronda, 0);
        assert_eq!(p.jugador_mano(), JugadorId::Jugador2);
    }

    #[test]
    fn ronda_es_impar_retorna_jugador1_como_mano() {
        let mut p = crear_partida();
        p.iniciar().unwrap();

        assert_eq!(p.nro_ronda, 1);
        assert_eq!(p.jugador_mano(), JugadorId::Jugador1);
    }

    #[test]
    fn iniciar_partida_cambia_estado_de_partida() {
        let mut p = crear_partida();

        assert_eq!(p.estado, EstadoPartida::Esperando);

        p.iniciar().unwrap();
        assert_eq!(p.estado, EstadoPartida::EnJuego);
    }

    #[test]
    fn iniciar_partida_inicia_en_ronda_1() {
        let mut p = crear_partida();

        p.iniciar().unwrap();
        assert_eq!(p.nro_ronda, 1);
    }

    #[test]
    fn iniciar_partida_ya_iniciada_retorna_error() {
        let mut p = crear_partida();
        p.iniciar().unwrap();

        let resultado = p.iniciar();

        assert_eq!(p.estado, EstadoPartida::EnJuego);
        assert_eq!(resultado, Err("La partida ya ha sido iniciada".to_string()));
    }

    #[test]
    fn iniciar_ronda_incrementa_numero_de_ronda() {
        let mut p = crear_partida();

        p.iniciar_ronda().unwrap();
        assert_eq!(p.nro_ronda, 1);

        p.iniciar_ronda().unwrap();
        assert_eq!(p.nro_ronda, 2);

        p.iniciar_ronda().unwrap();
        assert_eq!(p.nro_ronda, 3);
    }

    #[test]
    fn iniciar_ronda_reinicia_bazas() {
        let mut p = crear_partida();

        let carta = Carta::new(Palo::Espada, 1);
        p.bazas = [[Some(carta.clone()), Some(carta.clone())]; 3];

        assert!(p.bazas.iter().all(|baza| {
            baza.iter().all(|carta| carta.is_some())
        }));

        p.iniciar_ronda().unwrap();

        assert!(p.bazas.iter().all(|baza| {
            baza.iter().all(|carta| carta.is_none())
        }));
    }

    #[test]
    fn iniciar_ronda_reinicia_resultados_de_las_bazas() {
        let mut p = crear_partida();

        p.resultados_baza = [Some(ResultadoBaza::Ganada(JugadorId::Jugador1)), Some(ResultadoBaza::Ganada(JugadorId::Jugador2)), Some(ResultadoBaza::Ganada(JugadorId::Jugador2))];
        assert!(p.resultados_baza.iter().all(|resultado_baza| resultado_baza.is_some()));

        p.iniciar_ronda().unwrap();
        assert!(p.resultados_baza.iter().all(|resultado_baza| resultado_baza.is_none()));

    }

    #[test]
    fn iniciar_ronda_reinicia_baza_actual() {
        let mut p = crear_partida();

        p.baza_actual = BazaActual::Tercera;
        assert_eq!(p.baza_actual, BazaActual::Tercera);

        p.iniciar_ronda().unwrap();
        assert_eq!(p.baza_actual, BazaActual::Primera);
    }

    #[test]
    fn jugar_carta_con_partida_no_iniciada_retorna_error() {
        let mut p = crear_partida();

        let carta = Carta::new(Palo::Espada, 1);
        assert_eq!(p.jugar_carta(JugadorId::Jugador1, carta), Err("La partida no está en juego".to_string()));
    }

    #[test]
    fn jugar_carta_por_jugador_que_no_corresponde_retorna_error() {
        let mut p = crear_partida();
        p.iniciar().unwrap();

        let carta = Carta::new(Palo::Espada, 1);
        assert_eq!(p.jugar_carta(JugadorId::Jugador2, carta), Err("No es el turno de este jugador".to_string()));
    }

    #[test]
    fn jugar_carta_por_jugador_que_ya_jugo_su_carta_retorna_error() {
        let mut p = crear_partida();
        p.iniciar().unwrap();

        let carta = Carta::new(Palo::Espada, 1);
        p.bazas[0][0] = Some(carta.clone());

        assert_eq!(p.jugar_carta(JugadorId::Jugador1, carta), Err("El jugador ya jugó su carta".to_string()));
    }

    #[test]
    fn jugar_carta_no_completa_la_baza_retorna_false() {
        let mut p = crear_partida();
        p.iniciar().unwrap();

        let carta = Carta::new(Palo::Espada, 1);

        assert!(!p.jugar_carta(JugadorId::Jugador1, carta).unwrap());
        assert_eq!(p.bazas[0][0].unwrap(), carta);
    }

    #[test]
    fn jugar_carta_completa_la_baza_retorna_true() {
        let mut p = crear_partida();
        p.iniciar().unwrap();

        let carta1 = Carta::new(Palo::Espada, 1);
        let carta2 = Carta::new(Palo::Espada, 7);
        p.bazas[0][0] = Some(carta1);

        p.turno_actual = JugadorId::Jugador2;

        assert!(p.jugar_carta(JugadorId::Jugador2, carta2).unwrap());
        assert_eq!(p.bazas[0][0].unwrap(), carta1);
        assert_eq!(p.bazas[0][1].unwrap(), carta2);
    }

    #[test]
    fn determinar_ganador_baza_con_baza_sin_cartas_retorna_error() {
        let mut p = crear_partida();

        assert_eq!(p.determinar_ganador_baza(), Err("La baza no está completa".to_string()));
    }

    #[test]
    fn determinar_ganador_baza_con_baza_incompleta_retorna_error() {
        let mut p = crear_partida();
        let carta = Carta::new(Palo::Copa, 4);

        p.bazas[0][0] = Some(carta);

        assert_eq!(p.determinar_ganador_baza(), Err("La baza no está completa".to_string()));
    }

    #[test]
    fn determinar_ganador_baza_gana_jugador1_retorna_ganador_jugador1() {
        let mut p = crear_partida();
        let carta1 = Carta::new(Palo::Espada, 7);
        let carta2 = Carta::new(Palo::Oro, 2);

        p.bazas[0][0] = Some(carta1); // Carta ganadora, del jugador1
        p.bazas[0][1] = Some(carta2); // Carta jugador2
        p.determinar_ganador_baza().unwrap();

        assert!(matches!(
            p.resultados_baza[0],
            Some(ResultadoBaza::Ganada(JugadorId::Jugador1))
        ));
    }

    #[test]
    fn determinar_ganador_baza_gana_jugador2_retorna_ganador_jugador2() {
        let mut p = crear_partida();
        let carta1 = Carta::new(Palo::Copa, 4);
        let carta2 = Carta::new(Palo::Oro, 2);

        p.bazas[0][0] = Some(carta1); // Carta del jugador1
        p.bazas[0][1] = Some(carta2); // Carta ganadora, del jugador2
        p.determinar_ganador_baza().unwrap();

        assert!(matches!(
            p.resultados_baza[0],
            Some(ResultadoBaza::Ganada(JugadorId::Jugador2))
        ));
    }

    #[test]
    fn determinar_ganador_baza_es_parda_retorna_parda() {
        let mut p = crear_partida();
        let carta1 = Carta::new(Palo::Copa, 2);
        let carta2 = Carta::new(Palo::Oro, 2);

        p.bazas[0][0] = Some(carta1); // Carta del jugador1
        p.bazas[0][1] = Some(carta2); // Carta ganadora, del jugador2
        p.determinar_ganador_baza().unwrap();

        assert!(matches!(
            p.resultados_baza[0],
            Some(ResultadoBaza::Parda)
        ));
    }

    #[test]
    fn determinar_ganador_ronda_jugador1_gana_las_dos_primeras_retorna_jugador1() {
        let mut p = crear_partida();
        p.resultados_baza = [Some(ResultadoBaza::Ganada(JugadorId::Jugador1)), Some(ResultadoBaza::Ganada(JugadorId::Jugador1)), None];

        assert_eq!(p.determinar_ganador_ronda(), Some(JugadorId::Jugador1));
    }

    #[test]
    fn determinar_ganador_ronda_jugador1_gana_la_primera_y_la_segunda_es_parda_retorna_jugador1() {
        let mut p = crear_partida();
        p.resultados_baza = [Some(ResultadoBaza::Ganada(JugadorId::Jugador1)), Some(ResultadoBaza::Parda), None];

        assert_eq!(p.determinar_ganador_ronda(), Some(JugadorId::Jugador1));
    }

    #[test]
    fn determinar_ganador_ronda_jugador2_gana_las_dos_primeras_retorna_jugador2() {
        let mut p = crear_partida();
        p.resultados_baza = [Some(ResultadoBaza::Ganada(JugadorId::Jugador2)), Some(ResultadoBaza::Ganada(JugadorId::Jugador2)), None];

        assert_eq!(p.determinar_ganador_ronda(), Some(JugadorId::Jugador2));
    }

    #[test]
    fn determinar_ganador_ronda_jugador2_gana_la_primera_y_la_segunda_es_parda_retorna_jugador2() {
        let mut p = crear_partida();
        p.resultados_baza = [Some(ResultadoBaza::Ganada(JugadorId::Jugador2)), Some(ResultadoBaza::Parda), None];

        assert_eq!(p.determinar_ganador_ronda(), Some(JugadorId::Jugador2));
    }

    #[test]
    fn determinar_ganador_ronda_primera_parda_y_jugador1_gana_la_segunda_retorna_jugador1() {
        let mut p = crear_partida();
        p.resultados_baza = [Some(ResultadoBaza::Parda), Some(ResultadoBaza::Ganada(JugadorId::Jugador1)), None];

        assert_eq!(p.determinar_ganador_ronda(), Some(JugadorId::Jugador1));
    }

    #[test]
    fn determinar_ganador_ronda_primera_parda_y_jugador2_gana_la_segunda_retorna_jugador2() {
        let mut p = crear_partida();
        p.resultados_baza = [Some(ResultadoBaza::Parda), Some(ResultadoBaza::Ganada(JugadorId::Jugador2)), None];

        assert_eq!(p.determinar_ganador_ronda(), Some(JugadorId::Jugador2));
    }

    #[test]
    fn determinar_ganador_ronda_dos_primeras_pardas_retorna_jugador_mano() {
        let mut p = crear_partida();
        p.resultados_baza = [Some(ResultadoBaza::Parda), Some(ResultadoBaza::Parda), None];

        assert_eq!(p.determinar_ganador_ronda(), Some(p.jugador_mano()));
    }

    #[test]
    fn determinar_ganador_ronda_jugador1_gana_primera_y_tercera_retorna_jugador1() {
        let mut p = crear_partida();
        p.resultados_baza = [
            Some(ResultadoBaza::Ganada(JugadorId::Jugador1)),
            Some(ResultadoBaza::Ganada(JugadorId::Jugador2)),
            Some(ResultadoBaza::Ganada(JugadorId::Jugador1)),
        ];

        assert_eq!(p.determinar_ganador_ronda(), Some(JugadorId::Jugador1));
    }

    #[test]
    fn determinar_ganador_ronda_jugador2_gana_primera_y_tercera_retorna_jugador2() {
        let mut p = crear_partida();
        p.resultados_baza = [
            Some(ResultadoBaza::Ganada(JugadorId::Jugador2)),
            Some(ResultadoBaza::Ganada(JugadorId::Jugador1)),
            Some(ResultadoBaza::Ganada(JugadorId::Jugador2)),
        ];

        assert_eq!(p.determinar_ganador_ronda(), Some(JugadorId::Jugador2));
    }

    #[test]
    fn determinar_ganador_ronda_jugador1_gana_primera_segunda_jugador2_y_tercera_es_parda_retorna_jugador1() {
        let mut p = crear_partida();
        p.resultados_baza = [
            Some(ResultadoBaza::Ganada(JugadorId::Jugador1)),
            Some(ResultadoBaza::Ganada(JugadorId::Jugador2)),
            Some(ResultadoBaza::Parda),
        ];

        assert_eq!(p.determinar_ganador_ronda(), Some(JugadorId::Jugador1));
    }

    #[test]
    fn determinar_ganador_ronda_jugador2_gana_primera_segunda_jugador1_y_tercera_es_parda_retorna_jugador2() {
        let mut p = crear_partida();
        p.resultados_baza = [
            Some(ResultadoBaza::Ganada(JugadorId::Jugador2)),
            Some(ResultadoBaza::Ganada(JugadorId::Jugador1)),
            Some(ResultadoBaza::Parda),
        ];

        assert_eq!(p.determinar_ganador_ronda(), Some(JugadorId::Jugador2));
    }

    #[test]
    fn determinar_ganador_ronda_sin_resultados_retorna_none() {
        let p = crear_partida();

        assert_eq!(p.determinar_ganador_ronda(), None);
    }

    #[test]
    fn avanzar_baza_cuando_la_baza_actual_no_ha_sido_resuelta_retorna_error() {
        let mut p = crear_partida();

        assert_eq!(p.avanzar_baza(), Err("Aún no se ha resuelto la baza actual".to_string()));
    }

    #[test]
    fn avanzar_baza_baza_primera_avanza_a_la_segunda() {
        let mut p = crear_partida();
        p.resultados_baza[0] = Some(ResultadoBaza::Parda);

        assert_eq!(p.baza_actual, BazaActual::Primera);
        p.avanzar_baza().unwrap();
        assert_eq!(p.baza_actual, BazaActual::Segunda);
    }

    #[test]
    fn avanzar_baza_baza_segunda_avanza_a_la_tercera() {
        let mut p = crear_partida();
        p.baza_actual = BazaActual::Segunda;
        p.resultados_baza[1] = Some(ResultadoBaza::Parda);

        assert_eq!(p.baza_actual, BazaActual::Segunda);
        p.avanzar_baza().unwrap();
        assert_eq!(p.baza_actual, BazaActual::Tercera);
    }

    #[test]
    fn avanzar_baza_con_baza_actual_tercera_retorna_error() {
        let mut p = crear_partida();
        p.resultados_baza[2] = Some(ResultadoBaza::Parda);
        p.baza_actual = BazaActual::Tercera;

        assert_eq!(p.avanzar_baza(), Err("No hay mas bazas disponibles".to_string()));
    }

    #[test]
    fn avanzar_baza_cuando_gana_jugador1_establece_su_turno() {
        let mut p = crear_partida();
        p.resultados_baza[0] = Some(ResultadoBaza::Ganada(JugadorId::Jugador1));
        p.turno_actual = JugadorId::Jugador2;

        p.avanzar_baza().unwrap();

        assert_eq!(p.turno_actual, JugadorId::Jugador1);
    }

    #[test]
    fn avanzar_baza_cuando_gana_jugador2_establece_su_turno() {
        let mut p = crear_partida();
        p.resultados_baza[0] = Some(ResultadoBaza::Ganada(JugadorId::Jugador2));
        p.turno_actual = JugadorId::Jugador1;

        p.avanzar_baza().unwrap();

        assert_eq!(p.turno_actual, JugadorId::Jugador2);
    }

    #[test]
    fn avanzar_baza_cuando_es_parda_establece_el_turno_al_jugador_mano() {
        let mut p = crear_partida();
        p.iniciar().unwrap();

        p.resultados_baza[0] = Some(ResultadoBaza::Parda);
        p.turno_actual = JugadorId::Jugador2;

        assert_eq!(p.jugador_mano(), JugadorId::Jugador1);

        p.avanzar_baza().unwrap();

        assert_eq!(p.turno_actual, JugadorId::Jugador1);
    }

    #[test]
    fn determinar_ganador_partida_cuando_ningun_jugador_alcanza_puntos_necesarios_retorna_none() {
        let p = crear_partida();

        assert_eq!(p.determinar_ganador_partida(), None);
    }

    #[test]
    fn determinar_ganador_partida_cuando_jugador1_alcanza_puntos_necesarios_retorna_jugador1() {
        let mut p = crear_partida();
        p.jugadores[0].sumar_puntos(PUNTOS_PARA_GANAR);

        assert_eq!(p.determinar_ganador_partida(), Some(JugadorId::Jugador1));
    }

    #[test]
    fn determinar_ganador_partida_cuando_jugador2_alcanza_puntos_necesarios_retorna_jugador2() {
        let mut p = crear_partida();
        p.jugadores[1].sumar_puntos(PUNTOS_PARA_GANAR);

        assert_eq!(p.determinar_ganador_partida(), Some(JugadorId::Jugador2));
    }

    #[test]
    fn determinar_ganador_partida_cuando_ambos_alcanzan_puntos_y_jugador1_tiene_mas_retorna_jugador1() {
        let mut p = crear_partida();
        p.jugadores[0].sumar_puntos(PUNTOS_PARA_GANAR + 2);
        p.jugadores[1].sumar_puntos(PUNTOS_PARA_GANAR);

        assert_eq!(p.determinar_ganador_partida(), Some(JugadorId::Jugador1));
    }

    #[test]
    fn determinar_ganador_partida_cuando_ambos_alcanzan_puntos_y_jugador2_tiene_mas_retorna_jugador2() {
        let mut p = crear_partida();
        p.jugadores[0].sumar_puntos(PUNTOS_PARA_GANAR);
        p.jugadores[1].sumar_puntos(PUNTOS_PARA_GANAR + 2);

        assert_eq!(p.determinar_ganador_partida(), Some(JugadorId::Jugador2));
    }

    #[test]
    fn determinar_ganador_partida_cuando_ambos_tienen_mismos_puntos_retorna_none() {
        let mut p = crear_partida();
        p.jugadores[0].sumar_puntos(PUNTOS_PARA_GANAR);
        p.jugadores[1].sumar_puntos(PUNTOS_PARA_GANAR);

        assert_eq!(p.determinar_ganador_partida(), None);
    }

    #[test]
    fn determinar_ganador_partida_cuando_jugador1_supera_puntos_necesarios_y_jugador2_no_llega_retorna_jugador1() {
        let mut p = crear_partida();
        p.jugadores[0].sumar_puntos(PUNTOS_PARA_GANAR + 1);
        p.jugadores[1].sumar_puntos(PUNTOS_PARA_GANAR - 1);

        assert_eq!(p.determinar_ganador_partida(), Some(JugadorId::Jugador1));
    }

    #[test]
    fn finalizar_ronda_cuando_gana_jugador1_suma_un_punto_a_jugador1() {
        let mut p = crear_partida();

        p.finalizar_ronda(JugadorId::Jugador1);

        assert_eq!(p.jugadores[0].puntos(), 1);
        assert_eq!(p.jugadores[1].puntos(), 0);
    }

    #[test]
    fn finalizar_ronda_cuando_gana_jugador2_suma_un_punto_a_jugador2() {
        let mut p = crear_partida();

        p.finalizar_ronda(JugadorId::Jugador2);

        assert_eq!(p.jugadores[0].puntos(), 0);
        assert_eq!(p.jugadores[1].puntos(), 1);
    }

    #[test]
    fn finalizar_ronda_cuando_gana_jugador1_y_alcanza_puntos_necesarios_retorna_jugador1() {
        let mut p = crear_partida();
        p.jugadores[0].sumar_puntos(PUNTOS_PARA_GANAR - 1);

        let resultado = p.finalizar_ronda(JugadorId::Jugador1);

        assert_eq!(resultado, Some(JugadorId::Jugador1));
        assert_eq!(p.jugadores[0].puntos(), PUNTOS_PARA_GANAR);
    }

    #[test]
    fn ejecutar_al_iniciar_partida_retorna_partida_iniciada() {
        let mut p = crear_partida();

        let resultado = p.ejecutar(AccionPartida::Iniciar);

        assert!(matches!(resultado, Ok(ResultadoAccion::PartidaIniciada)));
    }

    #[test]
    fn ejecutar_al_jugar_primera_carta_retorna_carta_jugada() {
        let mut p = crear_partida();
        p.iniciar().unwrap();

        let resultado = p.ejecutar(AccionPartida::JugarCarta {
            indice_jugador: JugadorId::Jugador1,
            carta: Carta::new(Palo::Espada, 7),
        });

        assert!(matches!(resultado, Ok(ResultadoAccion::CartaJugada)));
    }

    #[test]
    fn ejecutar_al_completar_baza_sin_definir_ganador_de_ronda_retorna_baza_completada() {
        let mut p = crear_partida();
        p.iniciar().unwrap();

        p.bazas[0][0] = Some(Carta::new(Palo::Espada, 7));
        p.turno_actual = JugadorId::Jugador2;

        let resultado = p.ejecutar(AccionPartida::JugarCarta {
            indice_jugador: JugadorId::Jugador2,
            carta: Carta::new(Palo::Oro, 2),
        });

        assert!(matches!(resultado, Ok(ResultadoAccion::BazaCompletada)));
        assert_eq!(p.baza_actual, BazaActual::Segunda);
    }

    #[test]
    fn ejecutar_al_finalizar_ronda_retorna_ronda_finalizada() {
        let mut p = crear_partida();
        p.iniciar().unwrap();

        p.resultados_baza[0] = Some(ResultadoBaza::Ganada(JugadorId::Jugador1));
        p.bazas[1][0] = Some(Carta::new(Palo::Espada, 7));
        p.baza_actual = BazaActual::Segunda;
        p.turno_actual = JugadorId::Jugador2;

        let resultado = p.ejecutar(AccionPartida::JugarCarta {
            indice_jugador: JugadorId::Jugador2,
            carta: Carta::new(Palo::Oro, 2),
        });

        assert!(matches!(resultado, Ok(ResultadoAccion::RondaFinalizada)));
        assert_eq!(p.jugadores[0].puntos(), 1);
        assert_eq!(p.nro_ronda, 2);
    }

    #[test]
    fn ejecutar_al_finalizar_partida_retorna_partida_finalizada_con_ganador() {
        let mut p = crear_partida();
        p.jugadores[0].sumar_puntos(PUNTOS_PARA_GANAR - 1);
        p.iniciar().unwrap();

        p.resultados_baza[0] = Some(ResultadoBaza::Ganada(JugadorId::Jugador1));
        p.bazas[1][0] = Some(Carta::new(Palo::Espada, 7));
        p.baza_actual = BazaActual::Segunda;
        p.turno_actual = JugadorId::Jugador2;

        let resultado = p.ejecutar(AccionPartida::JugarCarta {
            indice_jugador: JugadorId::Jugador2,
            carta: Carta::new(Palo::Oro, 2),
        });

        assert!(matches!(
            resultado,
            Ok(ResultadoAccion::PartidaFinalizada(JugadorId::Jugador1))
        ));

        assert_eq!(p.estado, EstadoPartida::Finalizada);
        assert_eq!(p.jugadores[0].puntos(), PUNTOS_PARA_GANAR);
    }

    #[test]
    fn partida_jugador1_gana_las_dos_primeras_bazas_finaliza_ronda() {
        let mut p = crear_partida();

        // Iniciar partida
        let resultado = p.ejecutar(AccionPartida::Iniciar);

        assert!(matches!(resultado, Ok(ResultadoAccion::PartidaIniciada)));
        assert_eq!(p.turno_actual, JugadorId::Jugador1);

        // PRIMERA BAZA
        // Jugador1 juega una carta ganadora.
        let resultado = p.ejecutar(AccionPartida::JugarCarta {
            indice_jugador: JugadorId::Jugador1,
            carta: Carta::new(Palo::Espada, 7),
        });

        assert!(matches!(resultado, Ok(ResultadoAccion::CartaJugada)));

        // Jugador2 responde.
        let resultado = p.ejecutar(AccionPartida::JugarCarta {
            indice_jugador: JugadorId::Jugador2,
            carta: Carta::new(Palo::Oro, 2),
        });

        assert!(matches!(resultado, Ok(ResultadoAccion::BazaCompletada)));

        assert!(matches!(
            p.resultados_baza[0],
            Some(ResultadoBaza::Ganada(JugadorId::Jugador1))
        ));

        assert_eq!(p.baza_actual, BazaActual::Segunda);
        assert_eq!(p.turno_actual, JugadorId::Jugador1);

        // SEGUNDA BAZA
        // Jugador1 vuelve a ganar.
        let resultado = p.ejecutar(AccionPartida::JugarCarta {
            indice_jugador: JugadorId::Jugador1,
            carta: Carta::new(Palo::Espada, 7),
        });

        assert!(matches!(resultado, Ok(ResultadoAccion::CartaJugada)));

        let resultado = p.ejecutar(AccionPartida::JugarCarta {
            indice_jugador: JugadorId::Jugador2,
            carta: Carta::new(Palo::Oro, 2),
        });

        assert!(matches!(resultado, Ok(ResultadoAccion::RondaFinalizada)));

        // VERIFICACIONES FINALES
        assert_eq!(p.jugadores[0].puntos(), 1);
        assert_eq!(p.jugadores[1].puntos(), 0);

        assert_eq!(p.nro_ronda, 2);
        assert_eq!(p.baza_actual, BazaActual::Primera);
        assert_eq!(p.estado, EstadoPartida::EnJuego);
    }
}
