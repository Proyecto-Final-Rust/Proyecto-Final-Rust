
use poise::serenity_prelude::{ChannelId, UserId};

use crate::modelos::{canto::{ErrorCanto, EstadoDelCanto}, carta::{Carta, ResultadoComparacion, comparar_cartas}, jugador::{ErrorJugador, Jugador}, mazo::Mazo, partida::ResultadoAccion::CantoRealizado};
use crate::modelos::{canto::Canto,canto::RespuestaJugador,canto::RespuestaCanto,canto::TipoCanto};

#[derive(PartialEq, Debug)]
pub enum ErrorPartida {
    PartidaYaIniciada,
    PartidaNoIniciada,
    PartidaFinalizada,

    CartasInsuficientes,
    BazaNoCompleta,
    CartaYaJugada,

    TurnoIncorrecto,

    BazaNoResuelta,
    NoHayMasBazasDisponibles,

    RespuestaDeCantoPendiente,
    NoHayCantoPendiente,
    PrimerCantoDebeSerTruco,
    CantoNoPermitido,
    NoSePuedeElevarCanto,

    ErrorJugador(ErrorJugador),
    ErrorCanto(ErrorCanto)
}

impl From<ErrorJugador> for ErrorPartida {
    fn from(error: ErrorJugador) -> Self {
        ErrorPartida::ErrorJugador(error)
    }
}
impl From<ErrorCanto> for ErrorPartida {
    fn from(error: ErrorCanto) -> Self {
        ErrorPartida::ErrorCanto(error)
    }
}

// Representa los posibles estados generales de una partida.
#[derive(PartialEq, Debug)]
pub enum EstadoPartida {
    Esperando,
    EsperandoRespuesta,
    EnJuego,
    Finalizada
}


// Representa el resultado de comparar las cartas de una baza.
#[derive(Copy, Clone, Debug)]
pub enum ResultadoBaza {
    Ganada(JugadorId),
    Parda
}


// Representa las acciones que pueden solicitarse sobre una partida.
//
// Las acciones relacionadas con los cantos permiten que los comandos
// de Discord se comuniquen con Partida sin acceder directamente
// a sus variables internas.
#[derive(Debug)]
pub enum AccionPartida {
    Iniciar,
    JugarCarta {
        indice_jugador: JugadorId,
        carta: Carta,
    },

    // Solicita realizar un canto o elevar uno que ya fue aceptado.
    // Partida recibe el jugador que realiza la acción y el nivel de canto.
    Cantar{
        indice_jugador:JugadorId,
        tipocanto:TipoCanto,
    },

    // Solicita responder a un canto pendiente.
    // La respuesta puede ser Quiero, NoQuiero o SiguienteCanto.
    Responder{
        indice_jugador:JugadorId,
        respuesta:RespuestaJugador
    },
}


// Representa los resultados que puede devolver la ejecución
// de una acción sobre la partida.
#[derive(Debug)]
pub enum ResultadoAccion {
    PartidaIniciada,
    CartaJugada,
    BazaCompletada,
    RondaFinalizada,
    PartidaFinalizada(JugadorId),

    // Informa que se realizó un canto o una nueva elevación.
    CantoRealizado,

    // Informa que se procesó correctamente una respuesta a un canto.
    CantoRespondido,
}


// Identifica a los dos jugadores de la partida.
#[derive(Debug, PartialEq, Copy, Clone)]
pub enum JugadorId {
    Jugador1 = 0,
    Jugador2 = 1
}


// Representa las tres bazas que componen una ronda.
#[derive(Debug, Copy, Clone, PartialEq)]
pub enum BazaActual {
    Primera = 0,
    Segunda = 1,
    Tercera = 2
}


// Estructura principal que administra el desarrollo general de la partida.
//
// Se encarga de controlar los turnos, las rondas, las cartas,
// los puntos y la comunicación con otras estructuras.
//
// En relación con los cantos, Partida solamente almacena una instancia
// opcional de Canto y utiliza sus funciones públicas para interactuar
// con ella.
//
// Las reglas internas de los cantos permanecen encapsuladas en Canto.
#[derive(Debug)]
pub struct Partida {
    id: ChannelId,
    nro_ronda: u8,
    jugadores: [Jugador; 2],

    // Almacena el canto actual de la ronda.
    //
    // None significa que todavía no se realizó ningún canto.
    // Some(Canto) significa que existe una instancia que administra
    // los registros, estados y reglas del canto actual.
    //
    // Partida no accede directamente a los campos internos de Canto.
    canto:Option<Canto>,

    estado: EstadoPartida,
    mazo: Mazo,
    turno_actual: JugadorId,
    bazas: [[Option<Carta>; 2]; 3],
    resultados_baza: [Option<ResultadoBaza>; 3],
    baza_actual: BazaActual,
}


// Cantidad de puntos necesaria para ganar la partida.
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
    pub fn siguiente(&self) -> Self {
        match self {
            Self::Jugador1 => Self::Jugador2,
            Self::Jugador2 => Self::Jugador1,
        }
    }
}


impl Partida {

    // Construye una nueva partida con los jugadores recibidos.
    //
    // Inicializa todas las variables necesarias para comenzar
    // una partida y deja canto en None porque todavía no existe
    // ningún canto realizado.
    pub fn new(id: ChannelId, jugadores: [Jugador; 2]) -> Partida {
        return Partida {
            id,
            nro_ronda: 0,
            jugadores,
            canto:None,
            estado: EstadoPartida::Esperando,
            mazo: Mazo::new(),
            turno_actual: JugadorId::Jugador1,
            bazas: [[None, None]; 3],
            resultados_baza: [None; 3],
            baza_actual: BazaActual::Primera,
        }
    }


    /// Devuelve el jugador que es mano actualmente en la partida.
    ///
    /// Si la ronda es impar, será mano quien creó la partida.
    /// Si es par, el jugador que se ha unido será mano.
    fn jugador_mano(&self) -> JugadorId {
        if self.nro_ronda % 2 != 0 {
            JugadorId::Jugador1
        } else {
            JugadorId::Jugador2
        }
    }


    // Comprueba si el jugador recibido es quien tiene el turno actual.
    fn es_mi_turno(&self, jugador_id: JugadorId)->bool{
        self.turno_actual == jugador_id
    }


    /// Inicia la partida.
    /// Cambia el estado de Esperando a EnJuego.
    fn iniciar(&mut self) -> Result<(), ErrorPartida> {
        if self.estado != EstadoPartida::Esperando {
            return Err(ErrorPartida::PartidaYaIniciada);
        }

        self.estado = EstadoPartida::EnJuego;
        self.iniciar_ronda()?;

        Ok(())
    }


    /// Inicia una nueva ronda.
    ///
    /// Reinicia las variables correspondientes a las bazas,
    /// reparte las cartas y determina quién comienza.
    ///
    /// También reinicia canto a None porque cada nueva ronda
    /// comienza sin ningún canto pendiente ni apuesta anterior.
    fn iniciar_ronda(&mut self) -> Result<(), ErrorPartida> {
        self.nro_ronda += 1;
        self.mazo.reiniciar_y_barajar();

        self.repartir_cartas()?;

        self.bazas = [[None, None]; 3];
        self.resultados_baza = [None; 3];
        self.baza_actual = BazaActual::Primera;

        // Se elimina el canto de la ronda anterior.
        // La nueva ronda comienza sin apuestas adicionales.
        self.canto = None;

        self.turno_actual = self.jugador_mano();

        Ok(())
    }


    /// Reparte tres cartas a cada jugador.
    fn repartir_cartas(&mut self) -> Result<(), ErrorPartida> {
        for jugador in &mut self.jugadores {
            let mut cartas = Vec::with_capacity(3);

            for _ in 0..3 {
                let carta = self.mazo
                    .tomar_carta()
                    .ok_or(ErrorPartida::CartasInsuficientes)?;

                cartas.push(carta);
            }

            jugador.repartir_cartas(cartas)?;
        }

        Ok(())
    }


    /// Recibe la carta jugada por un jugador y la almacena
    /// en la posición correspondiente de la baza actual.
    ///
    /// # Returns
    /// Devuelve un booleano determinando si la baza actual
    /// se completó, o devuelve un string como error
    /// si algo ha salido mal.
    fn jugar_carta(
        &mut self,
        jugador_id: JugadorId,
        carta: Carta
    ) -> Result<bool, ErrorPartida> {
        if self.estado != EstadoPartida::EnJuego {
            return Err(ErrorPartida::PartidaNoIniciada);
        }

        if !self.es_mi_turno(jugador_id){
            return Err(ErrorPartida::TurnoIncorrecto);
        }

        let baza = &mut self.bazas[self.baza_actual as usize];

        if baza[jugador_id as usize].is_some() {
            return Err(ErrorPartida::CartaYaJugada);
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
    fn determinar_ganador_baza(&mut self) -> Result<(), ErrorPartida> {
        let baza = &self.bazas[self.baza_actual as usize];

        let (Some(carta_0), Some(carta_1)) = (&baza[0], &baza[1]) else {
            return Err(ErrorPartida::BazaNoCompleta);
        };

        let resultado = comparar_cartas(carta_0, carta_1);

        self.resultados_baza[self.baza_actual as usize] = Some(match resultado {
            ResultadoComparacion::GanaPrimera => ResultadoBaza::Ganada(JugadorId::Jugador1),
            ResultadoComparacion::GanaSegunda => ResultadoBaza::Ganada(JugadorId::Jugador2),
            ResultadoComparacion::Parda => ResultadoBaza::Parda,
        });

        Ok(())
    }


    /// Se determina quién es el ganador de la ronda.
    ///
    /// # Returns
    /// Some => Ganador de la ronda.
    /// None => Aún no hay ganador.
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

            // A gana la primera y B gana la segunda -> Gana quien ganó la tercera.
            [Some(ResultadoBaza::Ganada(JugadorId::Jugador1)), Some(ResultadoBaza::Ganada(JugadorId::Jugador2)), Some(ResultadoBaza::Ganada(JugadorId::Jugador1))] => Some(JugadorId::Jugador1),
            [Some(ResultadoBaza::Ganada(JugadorId::Jugador1)), Some(ResultadoBaza::Ganada(JugadorId::Jugador2)), Some(ResultadoBaza::Ganada(JugadorId::Jugador2))] => Some(JugadorId::Jugador2),
            [Some(ResultadoBaza::Ganada(JugadorId::Jugador2)), Some(ResultadoBaza::Ganada(JugadorId::Jugador1)), Some(ResultadoBaza::Ganada(JugadorId::Jugador1))] => Some(JugadorId::Jugador1),
            [Some(ResultadoBaza::Ganada(JugadorId::Jugador2)), Some(ResultadoBaza::Ganada(JugadorId::Jugador1)), Some(ResultadoBaza::Ganada(JugadorId::Jugador2))] => Some(JugadorId::Jugador2),

            // A gana la primera, B gana la segunda y la tercera es parda -> Gana quien ganó la primera.
            [Some(ResultadoBaza::Ganada(JugadorId::Jugador1)), Some(ResultadoBaza::Ganada(JugadorId::Jugador2)), Some(ResultadoBaza::Parda)] => Some(JugadorId::Jugador1),
            [Some(ResultadoBaza::Ganada(JugadorId::Jugador2)), Some(ResultadoBaza::Ganada(JugadorId::Jugador1)), Some(ResultadoBaza::Parda)] => Some(JugadorId::Jugador2),

            // No se definió ganador, el juego continúa.
            _ => None
        }
    }


    // Avanza a la siguiente baza y determina qué jugador comienza.
    fn avanzar_baza(&mut self) -> Result<(), ErrorPartida> {
        if self.resultados_baza[self.baza_actual as usize].is_none() {
            return Err(ErrorPartida::BazaNoResuelta);
        }

        let Some(siguiente) = self.baza_actual.siguiente() else {
            return Err(ErrorPartida::NoHayMasBazasDisponibles);
        };

        match self.resultados_baza[self.baza_actual as usize] {
            Some(ResultadoBaza::Ganada(jugador_id)) => self.turno_actual = jugador_id,
            Some(ResultadoBaza::Parda) =>  self.turno_actual = self.jugador_mano(),
            None => {}
        };

        self.baza_actual = siguiente;

        Ok(())
    }


    // Determina el jugador ganador de la partida.
    //
    // #Returns
    // - El ganador de la partida.
    // - None si aún no se definió el ganador o si hay empate.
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


    // Finaliza la ronda y determina si un jugador alcanzó
    // los puntos necesarios para ganar la partida.
    //
    // Recibe el ganador de la ronda y la cantidad de puntos
    // que debe recibir.
    //
    // # Returns
    // Devuelve Some con el ganador de la partida si terminó,
    // o None si todavía debe continuar.
    fn finalizar_ronda(&mut self, ganador: JugadorId,cantidad_puntos:u8) -> Option<JugadorId> {
        match ganador {
            JugadorId::Jugador1 => self.jugadores[0].sumar_puntos(cantidad_puntos),
            JugadorId::Jugador2 => self.jugadores[1].sumar_puntos(cantidad_puntos),
        };

        self.determinar_ganador_partida()
    }


    // Calcula los puntos que se están jugando en la ronda.
    //
    // Si no hubo ningún canto, la ronda vale un punto.
    //
    // Si existe una instancia de Canto, obtiene su valor de apuesta
    // mediante get_valor_apuesta().
    //
    // De esta manera, Partida no necesita conocer cuánto vale cada
    // tipo de canto ni implementar las reglas de puntuación.
    // Esa información está encapsulada dentro de Canto.
    fn calcular_puntos_de_ronda(&self)->u8{
        match &self.canto{
            None => 1,
            Some(c)=>c.get_valor_apuesta()
        }
    }


    // Procesa la finalización de una ronda.
    //
    // Recibe el ganador y los puntos que corresponden a esa ronda.
    // Distribuye los puntos y comprueba si alguien ganó la partida.
    //
    // Si la partida continúa, inicia automáticamente una nueva ronda.
    fn procesar_fin_ronda(&mut self,ganador: JugadorId,puntos: u8) -> Result<ResultadoAccion, ErrorPartida> {
        let ganador_partida = self.finalizar_ronda(ganador, puntos);

        if let Some(ganador) = ganador_partida {
            self.estado = EstadoPartida::Finalizada;
            return Ok(ResultadoAccion::PartidaFinalizada(ganador));
        }
        self.estado = EstadoPartida::EnJuego;
        self.iniciar_ronda()?;

        Ok(ResultadoAccion::RondaFinalizada)
    }


    /// Función central que actúa como punto de entrada para
    /// todas las acciones de la partida.
    ///
    /// Los comandos de Discord envían las acciones a esta función.
    /// Partida valida el flujo general y delega las operaciones
    /// correspondientes en las estructuras encargadas de cada responsabilidad.
    pub fn ejecutar(&mut self,accion: AccionPartida) -> Result<ResultadoAccion, ErrorPartida> {

        // Mientras haya un canto pendiente de respuesta, no se permite
        // realizar acciones normales como jugar cartas o iniciar otro canto.
        //
        // La única acción permitida durante este estado es Responder.
        //
        // De esta manera se pausa temporalmente el desarrollo normal
        // de la partida hasta que se resuelva la interacción del canto.
        if self.estado == EstadoPartida::EsperandoRespuesta && {
            match &accion {
                AccionPartida::Responder { indice_jugador, respuesta }=> false,
                _=> true,
            }
        }
        {
            return Err(ErrorPartida::RespuestaDeCantoPendiente);
        }


        match accion {

            AccionPartida::Iniciar => {
                self.iniciar()?;
                Ok(ResultadoAccion::PartidaIniciada)
            }


            AccionPartida::JugarCarta {indice_jugador,carta} => {
                if self.canto.as_ref().is_some_and(|c|c.get_estado() != EstadoDelCanto::CantoAceptado) {
                    return Err(ErrorPartida::RespuestaDeCantoPendiente);
                }

                if !self.es_mi_turno(indice_jugador) {
                    return Err(ErrorPartida::TurnoIncorrecto);
                }
                let baza_completa = self.jugar_carta(indice_jugador, carta)?;

                if !baza_completa {
                    return Ok(ResultadoAccion::CartaJugada);
                }

                self.determinar_ganador_baza()?;

                if let Some(ganador) = self.determinar_ganador_ronda() {
                    let puntos =self.calcular_puntos_de_ronda();
                    return self.procesar_fin_ronda(ganador, puntos);
                }

                self.avanzar_baza()?;

                Ok(ResultadoAccion::BazaCompletada)
            },


            // PROCESAMIENTO DE UN CANTO O UNA ELEVACIÓN.
            //
            // Esta acción llega cuando un jugador quiere realizar un canto.
            //
            // Partida se encarga de comprobar que la partida esté en juego
            // y que sea el turno del jugador correspondiente.
            //
            // Luego delega las reglas internas del canto en la estructura Canto.
            //
            // Si todavía no existe un canto, crea una nueva instancia.
            // Si ya existe uno, solicita elevarlo mediante elevar_canto().
            //
            // Cuando la operación es válida, cambia el estado de la partida
            // para esperar la respuesta del rival.
            AccionPartida::Cantar{indice_jugador,tipocanto}=>{

                // No se permite cantar si la partida no está desarrollándose.
                if self.estado != EstadoPartida::EnJuego {
                    return Err(ErrorPartida::CantoNoPermitido);
                }

                if !self.es_mi_turno(indice_jugador) {
                    return Err(ErrorPartida::TurnoIncorrecto);
                }
                // Si todavía no existe un canto en la ronda, se crea uno nuevo.
                //
                // Canto::new() registra internamente al jugador que cantó,
                // el tipo de canto, su estado inicial y el valor de la apuesta.
                if self.canto.is_none(){
                    if tipocanto != TipoCanto::Truco {
                        return Err(ErrorPartida::PrimerCantoDebeSerTruco);
                    }

                    self.canto=Some(Canto::new(indice_jugador));

                }else{

                    // Si ya existe un canto, significa que hubo una apuesta anterior.
                    // En ese caso se solicita elevar el nivel del canto existente.
                    //
                    // as_mut() permite obtener una referencia mutable a Canto
                    // para poder modificar sus registros internos mediante
                    // sus funciones públicas, sin acceder directamente a sus campos.
                    let canto = self.canto.as_mut().unwrap();

                    // Se delega en Canto la validación de las reglas de elevación.
                    //
                    // Partida solamente necesita comprobar que la operación
                    // haya devuelto SeCanto.
                    //
                    // Si Canto devuelve un error o cualquier otro resultado,
                    // se considera que la elevación no pudo realizarse.
                    match canto.elevar_canto(&indice_jugador,&tipocanto){
                        Ok(RespuestaCanto::SeCanto)=>{},
                        _ => return Err(ErrorPartida::NoSePuedeElevarCanto),
                    }
                }

             
            // Se pausa el desarrollo normal de la partida.
            // El turno de cartas se conserva para reanudarlo
            // cuando el canto sea aceptado.
                self.estado = EstadoPartida::EsperandoRespuesta;

                Ok(ResultadoAccion::CantoRealizado)
            },


            // PROCESAMIENTO DE UNA RESPUESTA A UN CANTO.
            //
            // Esta acción llega cuando un jugador responde al canto pendiente.
            //
            // Partida comprueba que exista una respuesta pendiente y que
            // el jugador tenga el turno correspondiente.
            //
            // Después delega el procesamiento de la respuesta en Canto
            // mediante actualizar_respuesta().
            //
            // Canto valida la respuesta, actualiza sus registros internos
            // y devuelve un resultado mediante RespuestaCanto.
            //
            // Partida interpreta ese resultado para continuar el flujo general.
            AccionPartida::Responder { indice_jugador,respuesta }=>{

                // Solo se puede responder si existe un canto pendiente.
                if self.estado != EstadoPartida::EsperandoRespuesta {
                    return Err(ErrorPartida::NoHayCantoPendiente);
                }


                // Se obtiene una referencia mutable a la instancia de Canto.
                //
                // Si existe, se invoca actualizar_respuesta() para delegar
                // en Canto la validación y el procesamiento de la respuesta.
                //
                // Si no existe ninguna instancia, significa que no hay
                // ningún canto registrado al que responder.
                let respuesta_canto = match self.canto.as_mut() {

                    Some(canto) => {

                        // Canto procesa la respuesta y devuelve un resultado.
                        // Si se produce un error, Partida detiene la operación.
                        canto.actualizar_respuesta(&indice_jugador, &respuesta)?
                    }

                    None => return Err(ErrorPartida::NoHayCantoPendiente),
                };


                // Partida interpreta el resultado devuelto por Canto.
                //
                // Es importante destacar que aquí no se vuelven a implementar
                // las reglas de los cantos. Solamente se administra el flujo
                // de la partida según el resultado recibido.
                match respuesta_canto{

                    // EL CANTO FUE ACEPTADO.
                    //
                    // Canto ya actualizó internamente su estado y el valor
                    // de la apuesta.
                    //
                    // Partida reanuda el juego normal y devuelve el turno
                    // al jugador que realizó la respuesta.
                    //
                    // Los puntos se distribuirán cuando finalice la ronda,
                    // utilizando calcular_puntos_de_ronda().
                    RespuestaCanto::SeAcepto =>{

                        // Se mantiene el flujo normal y se espera otra acción.
                        self.estado=EstadoPartida::EnJuego;

                        Ok(ResultadoAccion::CantoRespondido)
                    },


                    // EL CANTO FUE RECHAZADO.
                    //
                    // Canto determina quién es el ganador del rechazo
                    // y devuelve ese jugador mediante RespuestaCanto.
                    //
                    // Partida obtiene el valor de la apuesta actualizado
                    // y se encarga de distribuir los puntos al ganador.
                    //
                    // No necesita conocer cómo se calcula el puntaje
                    // por rechazar un determinado canto.
                    RespuestaCanto::SeRechazo { ganador }=>{

                        // Se calculan los puntos correspondientes y se finaliza la ronda.
                        let puntos=self.calcular_puntos_de_ronda();

                        self.procesar_fin_ronda(ganador, puntos)
                    },


                    // SE REALIZÓ UNA NUEVA ELEVACIÓN.
                    //
                    // Canto procesó la elevación y actualizó internamente
                    // quién realizó el nuevo canto, su nivel y su estado.
                    //
                    // Partida solamente necesita volver a esperar una respuesta
                    // y cambiar el turno al rival.
                    //
                    // El juego permanece pausado hasta que se responda
                    // al nuevo nivel de apuesta.
                    RespuestaCanto::SeCanto=>{

                        // Se mantiene la partida esperando una nueva respuesta.
                        self.estado = EstadoPartida::EsperandoRespuesta;

                        Ok(ResultadoAccion::CantoRealizado)
                    },
                }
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
        assert_eq!(resultado, Err(ErrorPartida::PartidaYaIniciada));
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
        assert_eq!(p.jugar_carta(JugadorId::Jugador1, carta), Err(ErrorPartida::PartidaNoIniciada));
    }

    #[test]
    fn jugar_carta_por_jugador_que_no_corresponde_retorna_error() {
        let mut p = crear_partida();
        p.iniciar().unwrap();

        let carta = Carta::new(Palo::Espada, 1);
        assert_eq!(p.jugar_carta(JugadorId::Jugador2, carta), Err(ErrorPartida::TurnoIncorrecto));
    }

    #[test]
    fn jugar_carta_por_jugador_que_ya_jugo_su_carta_retorna_error() {
        let mut p = crear_partida();
        p.iniciar().unwrap();

        let carta = Carta::new(Palo::Espada, 1);
        p.bazas[0][0] = Some(carta.clone());

        assert_eq!(p.jugar_carta(JugadorId::Jugador1, carta), Err(ErrorPartida::CartaYaJugada));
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

        assert_eq!(p.determinar_ganador_baza(), Err(ErrorPartida::BazaNoCompleta));
    }

    #[test]
    fn determinar_ganador_baza_con_baza_incompleta_retorna_error() {
        let mut p = crear_partida();
        let carta = Carta::new(Palo::Copa, 4);

        p.bazas[0][0] = Some(carta);

        assert_eq!(p.determinar_ganador_baza(), Err(ErrorPartida::BazaNoCompleta));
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

        assert_eq!(p.avanzar_baza(), Err(ErrorPartida::BazaNoResuelta));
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

        assert_eq!(p.avanzar_baza(), Err(ErrorPartida::NoHayMasBazasDisponibles));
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

        p.finalizar_ronda(JugadorId::Jugador1,1);

        assert_eq!(p.jugadores[0].puntos(), 1);
        assert_eq!(p.jugadores[1].puntos(), 0);
    }

    #[test]
    fn finalizar_ronda_cuando_gana_jugador2_suma_un_punto_a_jugador2() {
        let mut p = crear_partida();

        p.finalizar_ronda(JugadorId::Jugador2,1);

        assert_eq!(p.jugadores[0].puntos(), 0);
        assert_eq!(p.jugadores[1].puntos(), 1);
    }

    #[test]
    fn finalizar_ronda_cuando_gana_jugador1_y_alcanza_puntos_necesarios_retorna_jugador1() {
        let mut p = crear_partida();
        p.jugadores[0].sumar_puntos(PUNTOS_PARA_GANAR - 1);

        let resultado = p.finalizar_ronda(JugadorId::Jugador1,1);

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

    //TEST DE CANTOS
    // ---- Helpers para los tests de cantos ----

    fn cantar(p: &mut Partida, jugador: JugadorId, tipocanto: TipoCanto) -> Result<ResultadoAccion, ErrorPartida> {
        p.ejecutar(AccionPartida::Cantar { indice_jugador: jugador, tipocanto })
    }

    fn responder(p: &mut Partida, jugador: JugadorId, respuesta: RespuestaJugador) -> Result<ResultadoAccion, ErrorPartida> {
        p.ejecutar(AccionPartida::Responder { indice_jugador: jugador, respuesta })
    }

    fn jugar(p: &mut Partida, jugador: JugadorId, carta: Carta) -> Result<ResultadoAccion, ErrorPartida> {
        p.ejecutar(AccionPartida::JugarCarta { indice_jugador: jugador, carta })
    }

    //TEST DE CANTOS

    #[test]
    fn ejecutar_primer_canto() {
        let mut p = crear_partida();
        p.iniciar().unwrap();

        let resultado = cantar(&mut p, JugadorId::Jugador1, TipoCanto::Truco);

        assert!(matches!(resultado, Ok(ResultadoAccion::CantoRealizado)));
        assert!(p.canto.is_some());
        assert_eq!(p.estado, EstadoPartida::EsperandoRespuesta);
        assert_eq!(p.turno_actual, JugadorId::Jugador1);
    }
    #[test]
    fn ejecutar_primer_canto_no_permite_retruco() {
        let mut p = crear_partida();
        p.iniciar().unwrap();

        let resultado = cantar(&mut p, JugadorId::Jugador1, TipoCanto::Retruco);

      
        assert!(p.canto.is_none());
        assert_eq!(p.estado, EstadoPartida::EnJuego);
        assert_eq!(p.turno_actual, JugadorId::Jugador1);
    }
    #[test]
    fn ejecutar_canto_no_puede_responder_el_mismo_jugador() {
        let mut p = crear_partida();
        p.iniciar().unwrap();

        cantar(&mut p, JugadorId::Jugador1, TipoCanto::Truco).unwrap();

        let resultado = responder(
            &mut p,
            JugadorId::Jugador1,
            RespuestaJugador::Quiero
        );

        assert!(resultado.is_err());
        assert_eq!(p.estado, EstadoPartida::EsperandoRespuesta);
        assert_eq!(p.turno_actual, JugadorId::Jugador1);
    }
    #[test]
    fn ejecutar_retruco_no_puede_responder_el_mismo_jugador() {
        let mut p = crear_partida();
        p.iniciar().unwrap();

        cantar(&mut p, JugadorId::Jugador1, TipoCanto::Truco).unwrap();

        responder(
            &mut p,
            JugadorId::Jugador2,
            RespuestaJugador::SiguienteCanto
        ).unwrap();

        let resultado = responder(
            &mut p,
            JugadorId::Jugador2,
            RespuestaJugador::Quiero
        );

        assert!(resultado.is_err());
        assert_eq!(p.estado, EstadoPartida::EsperandoRespuesta);
        assert_eq!(p.turno_actual, JugadorId::Jugador1);
    }
    #[test]
    fn ejecutar_accion_cantar_estado_esperandoRespuesta() {
        let mut p = crear_partida();
        p.iniciar().unwrap();
        cantar(&mut p, JugadorId::Jugador1, TipoCanto::Truco).unwrap();

        let error = cantar(&mut p, JugadorId::Jugador2, TipoCanto::Retruco).unwrap_err();

        assert_eq!(error, ErrorPartida::RespuestaDeCantoPendiente);
        assert_eq!(p.estado, EstadoPartida::EsperandoRespuesta);
    }

    #[test]
    fn ejecutar_accion_jugar_carta_estado_esperandoRespuesta() {
        let mut p = crear_partida();
        p.iniciar().unwrap();
        cantar(&mut p, JugadorId::Jugador1, TipoCanto::Truco).unwrap();

        let error = jugar(&mut p, JugadorId::Jugador2, Carta::new(Palo::Espada, 7)).unwrap_err();

        assert_eq!(error, ErrorPartida::RespuestaDeCantoPendiente);
        assert!(p.bazas[0].iter().all(|c| c.is_none()));
    }

    #[test]
    fn ejecutar_accion_iniciar_estado_esperandoRespuesta() {
        let mut p = crear_partida();
        p.iniciar().unwrap();
        cantar(&mut p, JugadorId::Jugador1, TipoCanto::Truco).unwrap();

        let error = p.ejecutar(AccionPartida::Iniciar).unwrap_err();

        assert_eq!(error, ErrorPartida::RespuestaDeCantoPendiente);
    }

    #[test]
    fn ejecutar_accion_respuesta_estado_Esperando() {
        let mut p = crear_partida();

        let error = responder(&mut p, JugadorId::Jugador2, RespuestaJugador::Quiero).unwrap_err();

        assert_eq!(error, ErrorPartida::NoHayCantoPendiente);
    }

    #[test]
    fn ejecutar_accion_respuesta_estado_EsperandoEnjuego() {
        let mut p = crear_partida();
        p.iniciar().unwrap();

        let error = responder(&mut p, JugadorId::Jugador2, RespuestaJugador::Quiero).unwrap_err();

        assert_eq!(error, ErrorPartida::NoHayCantoPendiente);
    }

    #[test]
    fn ejecutar_accion_respuesta_estado_EsperandoRespuesta() {
        let mut p = crear_partida();
        p.iniciar().unwrap();
        cantar(&mut p, JugadorId::Jugador1, TipoCanto::Truco).unwrap();

        let resultado = responder(&mut p, JugadorId::Jugador2, RespuestaJugador::Quiero);

        assert!(matches!(resultado, Ok(ResultadoAccion::CantoRespondido)));
        assert_eq!(p.estado, EstadoPartida::EnJuego);
    }

    #[test]
    fn ejecutar_accion_respuesta_estado_Finalizada() {
        let mut p = crear_partida();
        p.iniciar().unwrap();
        p.estado = EstadoPartida::Finalizada;

        let error = responder(&mut p, JugadorId::Jugador1, RespuestaJugador::Quiero).unwrap_err();

        assert_eq!(error, ErrorPartida::NoHayCantoPendiente);
    }

    #[test]
    fn ejecutar_canto_truco_quiero() {
        let mut p = crear_partida();
        p.iniciar().unwrap();
        cantar(&mut p, JugadorId::Jugador1, TipoCanto::Truco).unwrap();

        let resultado = responder(&mut p, JugadorId::Jugador2, RespuestaJugador::Quiero);

        assert!(matches!(resultado, Ok(ResultadoAccion::CantoRespondido)));
        assert_eq!(p.estado, EstadoPartida::EnJuego);
        assert_eq!(p.turno_actual, JugadorId::Jugador1);
        assert_eq!(p.canto.as_ref().unwrap().get_valor_apuesta(), 2);
    }

    #[test]
    fn ejecutar_canto_truco_no_quiero() {
        let mut p = crear_partida();
        p.iniciar().unwrap();
        cantar(&mut p, JugadorId::Jugador1, TipoCanto::Truco).unwrap();

        let resultado = responder(&mut p, JugadorId::Jugador2, RespuestaJugador::NoQuiero);

        assert!(matches!(resultado, Ok(ResultadoAccion::RondaFinalizada)));
        assert_eq!(p.jugadores[0].puntos(), 1);
        assert_eq!(p.jugadores[1].puntos(), 0);
        assert!(p.canto.is_none());
        assert_eq!(p.estado, EstadoPartida::EnJuego);
    }

    #[test]
    fn ejecutar_canto_truco_subir_canto() {
        let mut p = crear_partida();
        p.iniciar().unwrap();
        cantar(&mut p, JugadorId::Jugador1, TipoCanto::Truco).unwrap();

        let resultado = responder(&mut p, JugadorId::Jugador2, RespuestaJugador::SiguienteCanto);

        assert!(matches!(resultado, Ok(ResultadoAccion::CantoRealizado)));
        assert_eq!(p.estado, EstadoPartida::EsperandoRespuesta);
        assert_eq!(p.turno_actual, JugadorId::Jugador1);
        assert_eq!(p.canto.as_ref().unwrap().get_valor_apuesta(), 3);
    }

    #[test]
    fn ejecutar_canto_Retruco_quiero() {
        let mut p = crear_partida();
        p.iniciar().unwrap();
        cantar(&mut p, JugadorId::Jugador1, TipoCanto::Truco).unwrap();
        responder(&mut p, JugadorId::Jugador2, RespuestaJugador::SiguienteCanto).unwrap();

        let resultado = responder(&mut p, JugadorId::Jugador1, RespuestaJugador::Quiero);

        assert!(matches!(resultado, Ok(ResultadoAccion::CantoRespondido)));
        assert_eq!(p.estado, EstadoPartida::EnJuego);
        assert_eq!(p.canto.as_ref().unwrap().get_valor_apuesta(), 3);
        assert_eq!(p.turno_actual, JugadorId::Jugador1);
    }

    #[test]
    fn ejecutar_canto_Retruco_no_quiero() {
        let mut p = crear_partida();
        p.iniciar().unwrap();
        cantar(&mut p, JugadorId::Jugador1, TipoCanto::Truco).unwrap();
        responder(&mut p, JugadorId::Jugador2, RespuestaJugador::SiguienteCanto).unwrap();

        let resultado = responder(&mut p, JugadorId::Jugador1, RespuestaJugador::NoQuiero);

        assert!(matches!(resultado, Ok(ResultadoAccion::RondaFinalizada)));
        assert_eq!(p.jugadores[0].puntos(), 0);
        assert_eq!(p.jugadores[1].puntos(), 2); // Vale el nivel anterior (Truco), no el Retruco.
    }

    #[test]
    fn ejecutar_canto_Retruco_subir_canto() {
        let mut p = crear_partida();
        p.iniciar().unwrap();
        cantar(&mut p, JugadorId::Jugador1, TipoCanto::Truco).unwrap();
        responder(&mut p, JugadorId::Jugador2, RespuestaJugador::SiguienteCanto).unwrap();

        let resultado = responder(&mut p, JugadorId::Jugador1, RespuestaJugador::SiguienteCanto);

        assert!(matches!(resultado, Ok(ResultadoAccion::CantoRealizado)));
        assert_eq!(p.estado, EstadoPartida::EsperandoRespuesta);
        assert_eq!(p.canto.as_ref().unwrap().get_valor_apuesta(), 4);
    }

    #[test]
    fn ejecutar_canto_valeCuatro_quiero() {
        let mut p = crear_partida();
        p.iniciar().unwrap();
        cantar(&mut p, JugadorId::Jugador1, TipoCanto::Truco).unwrap();
        responder(&mut p, JugadorId::Jugador2, RespuestaJugador::SiguienteCanto).unwrap();
        responder(&mut p, JugadorId::Jugador1, RespuestaJugador::SiguienteCanto).unwrap();

        let resultado = responder(&mut p, JugadorId::Jugador2, RespuestaJugador::Quiero);

        assert!(matches!(resultado, Ok(ResultadoAccion::CantoRespondido)));
        assert_eq!(p.estado, EstadoPartida::EnJuego);
        assert_eq!(p.canto.as_ref().unwrap().get_valor_apuesta(), 4);
    }

    #[test]
    fn ejecutar_canto_valeCuatr_no_quiero() {
        let mut p = crear_partida();
        p.iniciar().unwrap();
        cantar(&mut p, JugadorId::Jugador1, TipoCanto::Truco).unwrap();
        responder(&mut p, JugadorId::Jugador2, RespuestaJugador::SiguienteCanto).unwrap();
        responder(&mut p, JugadorId::Jugador1, RespuestaJugador::SiguienteCanto).unwrap();

        let resultado = responder(&mut p, JugadorId::Jugador2, RespuestaJugador::NoQuiero);

        assert!(matches!(resultado, Ok(ResultadoAccion::RondaFinalizada)));
        assert_eq!(p.jugadores[0].puntos(), 3); // Vale el nivel anterior (Retruco).
        assert_eq!(p.jugadores[1].puntos(), 0);
    }

    #[test]
    fn ejecutar_canto_valeCuatro_subir_canto() {
        let mut p = crear_partida();
        p.iniciar().unwrap();
        cantar(&mut p, JugadorId::Jugador1, TipoCanto::Truco).unwrap();
        responder(&mut p, JugadorId::Jugador2, RespuestaJugador::SiguienteCanto).unwrap();
        responder(&mut p, JugadorId::Jugador1, RespuestaJugador::SiguienteCanto).unwrap();

        // Vale Cuatro es el nivel máximo: no se puede subir más.
        let resultado = responder(&mut p, JugadorId::Jugador2, RespuestaJugador::SiguienteCanto);

        assert!(resultado.is_err());
        assert_eq!(p.estado, EstadoPartida::EsperandoRespuesta);
        assert_eq!(p.canto.as_ref().unwrap().get_valor_apuesta(), 4);
    }

    #[test]
    fn ejecutar_canto_truco_quiero_jugar_una_mano_retruco() {
        let mut p = crear_partida();
        p.iniciar().unwrap();
        cantar(&mut p, JugadorId::Jugador1, TipoCanto::Truco).unwrap();
        responder(&mut p, JugadorId::Jugador2, RespuestaJugador::Quiero).unwrap();
        jugar(&mut p, JugadorId::Jugador1, Carta::new(Palo::Espada, 7)).unwrap();

        // Ya se jugó una carta, así que el rival puede subir a Retruco en su turno.
        let resultado = cantar(&mut p, JugadorId::Jugador2, TipoCanto::Retruco);

        assert!(matches!(resultado, Ok(ResultadoAccion::CantoRealizado)));
        assert_eq!(p.estado, EstadoPartida::EsperandoRespuesta);
        assert_eq!(p.canto.as_ref().unwrap().get_valor_apuesta(), 3);
    }
    #[test]
    fn ejecutar_retruco_quiero_conserva_turno_original() {
        let mut p = crear_partida();
        p.iniciar().unwrap();

        cantar(&mut p, JugadorId::Jugador1, TipoCanto::Truco).unwrap();

        responder(
            &mut p,
            JugadorId::Jugador2,
            RespuestaJugador::SiguienteCanto
        ).unwrap();

        responder(
            &mut p,
            JugadorId::Jugador1,
            RespuestaJugador::Quiero
        ).unwrap();

        assert_eq!(p.turno_actual, JugadorId::Jugador1);

        let resultado = jugar(
            &mut p,
            JugadorId::Jugador1,
            Carta::new(Palo::Espada, 7)
        );

        assert!(resultado.is_ok());
        assert_eq!(p.turno_actual, JugadorId::Jugador2);
    }
}