
/*
QUERIDOS COMPAÑEROS, LEER ESTO ANTES DE CONTINUAR PORQUE ES UN POCO COMPLICADO JAJA.

DISEÑO Y FLUJO DE INTERACCIÓN:

La estructura Canto tiene como objetivo encapsular toda la lógica relacionada
con los cantos del Truco. Esto significa que debe encargarse de controlar
sus estados, registrar quién realizó cada canto, determinar quién tiene
derecho a responder, controlar las elevaciones y calcular el valor de la apuesta.

La estructura Partida NO debe conocer las reglas internas de los cantos.
Su responsabilidad es administrar el flujo general de la partida, las rondas,
los turnos y la distribución de los puntos.

Para lograr esta separación de responsabilidades, Partida solamente interactúa
con Canto mediante sus funciones públicas:

    - actualizar_respuesta()
    - elevar_canto()

FLUJO DE INTERACCIÓN:

1. Un jugador quiere cantar y envía un comando.

2. El comando llega a Partida, que verifica las condiciones generales necesarias
   y se comunica con Canto mediante sus funciones públicas.

3. Si es un canto inicial, Partida crea una instancia de Canto utilizando new().

4. Canto registra internamente quién realizó el canto, qué tipo de canto se hizo,
   cuál es su valor y en qué estado se encuentra.

5. Partida recibe el resultado de la operación y actúa en consecuencia:
   mientras exista un canto pendiente, suspende las acciones normales del juego
   y habilita las respuestas correspondientes.

6. Cuando el jugador rival responde, el comando vuelve a llegar a Partida.
   Esta se comunica nuevamente con Canto mediante actualizar_respuesta()
   o elevar_canto(), según corresponda.

7. Canto valida internamente si la respuesta es válida, actualiza sus registros
   y devuelve un resultado mediante RespuestaCanto.

8. Partida interpreta ese resultado y administra el flujo general:

   - SeAcepto:
     El canto fue aceptado. Se reanuda el juego con el nuevo valor de apuesta.
     Cuando corresponda finalizar la ronda, Partida distribuirá los puntos.

   - SeRechazo:
     El canto fue rechazado. Partida recibe quién es el ganador y administra
     la asignación de los puntos correspondientes.

   - SeCanto:
     Se realizó una nueva elevación. El juego continúa pausado y ahora corresponde
     responder al nuevo canto.

OBJETIVO DEL DISEÑO:

La idea principal es que Canto sea independiente de Partida en lo que respecta
a las reglas de dominio de los cantos.

Canto debe mantener encapsulados todos sus registros y variables internas.
Partida no necesita saber cómo se determina el siguiente canto, quién puede
responder, qué respuestas son válidas, cuál es el valor de cada apuesta
ni cómo se calcula el puntaje de un rechazo.

Toda esa lógica pertenece exclusivamente a Canto.

Partida solamente envía las operaciones solicitadas mediante las funciones
públicas, recibe el resultado y actúa en consecuencia.

De esta manera conseguimos separar las responsabilidades:
Canto administra las reglas de los cantos y Partida administra el desarrollo
general de la partida.
*/


use crate::modelos::partida::JugadorId;


// Errores que pueden producirse durante las operaciones de un canto.
#[derive(PartialEq, Debug)]
pub enum ErrorCanto{
    ErrorCantoMaximoAlcanzado,
    ErrorEstadoNoCorrespondiente,
    ErrorNoHayCantosPendientes,
    ErrorTurnoNoCorrespondiente,
    ErrorRespuestasNoValidas,
}


// Representa los posibles estados internos de un canto.
#[derive(Clone,PartialEq,Debug)]
pub enum EstadoDelCanto{
    CantoOfrecido,
    CantoRechazado,
    CantoAceptado,
}


// Representa los distintos niveles de canto disponibles.
// Posteriormente implementaremos aquí el envido y los demás cantos.
#[derive(Clone,PartialEq,Debug)]
pub enum TipoCanto{
    Truco,
    Retruco,
    Valecuatro
}


// Representa las posibles respuestas que puede dar un jugador
// ante un canto realizado por su rival.
#[derive(Clone,PartialEq,Debug)]
pub enum RespuestaJugador{
    Quiero,
    NoQuiero,
    SiguienteCanto
}


// Representa los resultados que Canto devuelve a Partida después
// de procesar una respuesta o una elevación.
//
// Partida utiliza este resultado para decidir cómo continuar el flujo
// general del juego, sin necesitar conocer las reglas internas de Canto.
#[derive(Clone,PartialEq)]
pub enum RespuestaCanto{
    SeAcepto,
    SeRechazo{ganador:JugadorId},
    SeCanto,
}


// Estructura encargada de administrar toda la lógica interna de los cantos.
//
// Mantiene encapsulados el nivel actual, el estado, el jugador que realizó
// el último canto y el valor de la apuesta.
//
// Partida solamente debe interactuar con esta estructura mediante
// sus funciones públicas.
#[derive(Clone,PartialEq,Debug)]
pub struct Canto{
    canto_actual: TipoCanto,
    estado_actual: EstadoDelCanto,
    jugador_que_canto: JugadorId,
    valor_apuesta : u8
}


impl Canto{

    // Construye una nueva instancia de Canto.
    // Registra al jugador que realizó el canto inicial, su tipo,
    // el estado inicial y el valor correspondiente a la apuesta.
    pub fn new(cantor:JugadorId)->Canto{
        Canto { canto_actual:TipoCanto::Truco, 
                estado_actual:EstadoDelCanto::CantoOfrecido,
                jugador_que_canto:cantor,
                valor_apuesta:Self::valor_canto(&TipoCanto::Truco)}
    }


    // Devuelve el valor actual de la apuesta.
    pub fn get_valor_apuesta(&self)->u8{
        self.valor_apuesta
    }
    pub fn get_estado(&self)->EstadoDelCanto{
        self.estado_actual.clone()
    }

    // Determina el valor de cada nivel de canto.
    // Esta información pertenece a Canto porque forma parte de sus reglas.
    fn valor_canto(canto:&TipoCanto)-> u8{
        match canto{
            TipoCanto::Truco => 2,
            TipoCanto::Retruco => 3,
            TipoCanto::Valecuatro => 4, 
        }
    }


    // Determina cuál es el siguiente nivel de canto permitido.
    // Devuelve None cuando ya se alcanzó el nivel máximo.
    fn siguiente_canto(&self,canto:&TipoCanto)->Option<TipoCanto>{
        match canto{
            TipoCanto::Truco => Some(TipoCanto::Retruco),
            TipoCanto::Retruco => Some(TipoCanto::Valecuatro),
            TipoCanto::Valecuatro => None,
        }
    }


    // Procesa una respuesta del jugador rival ante un canto pendiente.
    //
    // Valida si el jugador tiene derecho a responder y si la respuesta
    // corresponde al estado actual del canto.
    //
    // Según la respuesta recibida, actualiza los registros internos
    // y devuelve un resultado para que Partida pueda actuar.
    //
    // También permite realizar una nueva elevación mediante
    // RespuestaJugador::SiguienteCanto.
    pub fn actualizar_respuesta(&mut self,jugador_que_responde: &JugadorId,respuesta:&RespuestaJugador)->Result<RespuestaCanto,ErrorCanto>{

        // Si el canto ya fue rechazado, no existen respuestas pendientes.
        if self.estado_actual == EstadoDelCanto::CantoRechazado {
            return Err(ErrorCanto::ErrorNoHayCantosPendientes);
        }

        // El jugador que realizó el canto no puede responder a su propio canto.
        if *jugador_que_responde == self.jugador_que_canto {
            return Err(ErrorCanto::ErrorTurnoNoCorrespondiente);
        }

        // El rival siempre será el jugador contrario al que realizó el último canto.
        let rival = self.jugador_que_canto.siguiente();

        // Si el canto anterior fue aceptado, solamente se permite realizar
        // una nueva elevación. No se puede volver a responder quiero o no quiero.
        if self.estado_actual == EstadoDelCanto::CantoAceptado && *respuesta != RespuestaJugador::SiguienteCanto {
            return Err(ErrorCanto::ErrorRespuestasNoValidas);
        }

        // Procesa la respuesta recibida y actualiza el estado interno del canto.
        match respuesta{

            RespuestaJugador::SiguienteCanto => {
                if let Some(siguiente) = self.siguiente_canto(&self.canto_actual) {
                    
                    self.avanzar_canto(&siguiente)?;

                    self.jugador_que_canto = rival;
                    self.estado_actual = EstadoDelCanto::CantoOfrecido;
      
                    Ok(RespuestaCanto::SeCanto)
                } else {
                    Err(ErrorCanto::ErrorCantoMaximoAlcanzado)
                }
            }

            RespuestaJugador::Quiero => {

                self.estado_actual = EstadoDelCanto::CantoAceptado;
                self.valor_apuesta = Self::valor_canto(&self.canto_actual);
                Ok(RespuestaCanto::SeAcepto )
            }

            RespuestaJugador::NoQuiero => {
                self.estado_actual = EstadoDelCanto::CantoRechazado;
                self.valor_apuesta = Self::valor_canto(&self.canto_actual) -1 ;
                Ok(RespuestaCanto::SeRechazo {ganador: self.jugador_que_canto.clone()})
            }
            

        }
    }


    // Actualiza el nivel actual del canto.
    //
    // Comprueba que el nuevo nivel corresponda al siguiente permitido
    // y actualiza tanto el tipo de canto como el valor de la apuesta.
    //
    // Es una función privada porque solamente Canto debe controlar
    // cómo se realizan internamente las elevaciones.
    fn avanzar_canto(&mut self, nuevo_canto: &TipoCanto) -> Result<(), ErrorCanto> {
        let siguiente = self.siguiente_canto(&self.canto_actual).ok_or(ErrorCanto::ErrorCantoMaximoAlcanzado)?;

        if siguiente != *nuevo_canto {
            return Err(ErrorCanto::ErrorCantoMaximoAlcanzado);
        }

        self.canto_actual = siguiente;
        self.valor_apuesta = Self::valor_canto(&self.canto_actual);

        Ok(())
    }


    // Permite elevar el nivel de un canto que ya fue aceptado.
    //
    // Valida que el canto anterior haya sido aceptado, que el jugador
    // tenga derecho a realizar la elevación y que el nuevo nivel sea válido.
    //
    // Actualiza los registros internos y devuelve SeCanto para informar
    // a Partida que existe una nueva apuesta pendiente de respuesta.
    //
    // Es una función pública para que Partida pueda solicitar una elevación
    // sin necesitar conocer ni implementar las reglas internas de Canto.
    pub fn elevar_canto( &mut self,jugador: &JugadorId,nuevo_canto: &TipoCanto) -> Result<RespuestaCanto, ErrorCanto> {

        if self.estado_actual != EstadoDelCanto::CantoAceptado {
            return Err(ErrorCanto::ErrorEstadoNoCorrespondiente);
        }

        if *jugador == self.jugador_que_canto {
            return Err(ErrorCanto::ErrorTurnoNoCorrespondiente);
        }       

        self.avanzar_canto(nuevo_canto)?;

        self.jugador_que_canto = jugador.clone();
        self.estado_actual = EstadoDelCanto::CantoOfrecido;

        Ok(RespuestaCanto::SeCanto)
    }
}



#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_inicializa_campos_basicos() {
        let canto = Canto::new(JugadorId::Jugador1);

        assert!(canto.canto_actual == TipoCanto::Truco);
        assert!(canto.estado_actual == EstadoDelCanto::CantoOfrecido);
        assert!(canto.jugador_que_canto == JugadorId::Jugador1);
        assert!(canto.valor_apuesta == 2);
    }

    #[test]
    fn test_valor_canto_truco() {
        assert!(Canto::valor_canto(&TipoCanto::Truco) == 2);
    }

    #[test]
    fn test_valor_canto_retruco() {
        assert!(Canto::valor_canto(&TipoCanto::Retruco) == 3);
    }

    #[test]
    fn test_valor_canto_valecuatro() {
        assert!(Canto::valor_canto(&TipoCanto::Valecuatro) == 4);
    }

    #[test]
    fn test_siguiente_canto_truco_a_retruco() {
        let canto = Canto::new(JugadorId::Jugador1);
        let sig = canto.siguiente_canto(&TipoCanto::Truco);

        match sig {
            Some(tipo) => assert!(tipo == TipoCanto::Retruco),
            None => panic!("se esperaba Some(Retruco)"),
        }
    }

    #[test]
    fn test_siguiente_canto_retruco_a_valecuatro() {
        let canto = Canto::new(JugadorId::Jugador1);
        let sig = canto.siguiente_canto(&TipoCanto::Retruco);

        match sig {
            Some(tipo) => assert!(tipo == TipoCanto::Valecuatro),
            None => panic!("se esperaba Some(Valecuatro)"),
        }
    }

    #[test]
    fn test_siguiente_canto_valecuatro_es_none() {
        let canto = Canto::new(JugadorId::Jugador1);
        assert!(canto.siguiente_canto(&TipoCanto::Valecuatro).is_none());
    }

    #[test]
    fn test_actualizar_respuesta_rechazado_devuelve_error() {
        let mut canto = Canto::new(JugadorId::Jugador1);
        canto.estado_actual = EstadoDelCanto::CantoRechazado;
        canto.valor_apuesta = 1;

        let res = canto.actualizar_respuesta(
            &JugadorId::Jugador2,
            &RespuestaJugador::Quiero,
        );

        match res {
            Err(err) => assert!(err == ErrorCanto::ErrorNoHayCantosPendientes),
            Ok(_) => panic!("se esperaba error"),
        }

        assert!(canto.estado_actual == EstadoDelCanto::CantoRechazado);
        assert!(canto.valor_apuesta == 1);
    }

    #[test]
    fn test_actualizar_respuesta_aceptado_y_siguiente_canto_escala() {
        let mut canto = Canto::new(JugadorId::Jugador1);
        canto.estado_actual = EstadoDelCanto::CantoAceptado;
        canto.jugador_que_canto = JugadorId::Jugador1;
        canto.valor_apuesta = 2;

        let res = canto.actualizar_respuesta(
            &JugadorId::Jugador2,
            &RespuestaJugador::SiguienteCanto,
        );

        match res {
            Ok(resp) => assert!(resp == RespuestaCanto::SeCanto),
            Err(_) => panic!("se esperaba Ok(SeCanto)"),
        }

        assert!(canto.canto_actual == TipoCanto::Retruco);
        assert!(canto.estado_actual == EstadoDelCanto::CantoOfrecido);
        assert!(canto.jugador_que_canto == JugadorId::Jugador2);
        assert!(canto.valor_apuesta == 3);
    }

    #[test]
    fn test_actualizar_respuesta_aceptado_rechaza_quiero() {
        let mut canto_quiero = Canto::new(JugadorId::Jugador1);
        canto_quiero.estado_actual = EstadoDelCanto::CantoAceptado;
        canto_quiero.valor_apuesta = 2;

        let res_quiero = canto_quiero.actualizar_respuesta(
            &JugadorId::Jugador2,
            &RespuestaJugador::Quiero,
        );

        match res_quiero {
            Err(err) => assert!(err == ErrorCanto::ErrorRespuestasNoValidas),
            Ok(_) => panic!("se esperaba error"),
        }

        assert!(canto_quiero.estado_actual == EstadoDelCanto::CantoAceptado);
    }

    #[test]
    fn test_actualizar_respuesta_aceptado_rechaza_no_quiero() {
        let mut canto_no_quiero = Canto::new(JugadorId::Jugador1);
        canto_no_quiero.estado_actual = EstadoDelCanto::CantoAceptado;
        canto_no_quiero.valor_apuesta = 2;

        let res_no_quiero = canto_no_quiero.actualizar_respuesta(
            &JugadorId::Jugador2,
            &RespuestaJugador::NoQuiero,
        );

        match res_no_quiero {
            Err(err) => assert!(err == ErrorCanto::ErrorRespuestasNoValidas),
            Ok(_) => panic!("se esperaba error"),
        }

        assert!(canto_no_quiero.estado_actual == EstadoDelCanto::CantoAceptado);
    }

    #[test]
    fn test_ofrecido_siguiente_canto_actualiza_todo() {
        let mut canto = Canto::new(JugadorId::Jugador1);
        canto.estado_actual = EstadoDelCanto::CantoOfrecido;
        canto.jugador_que_canto = JugadorId::Jugador1;
        canto.valor_apuesta = 2;

        let res = canto.actualizar_respuesta(
            &JugadorId::Jugador2,
            &RespuestaJugador::SiguienteCanto,
        );

        match res {
            Ok(resp) => assert!(resp == RespuestaCanto::SeCanto),
            Err(_) => panic!("se esperaba Ok(SeCanto)"),
        }

        assert!(canto.canto_actual == TipoCanto::Retruco);
        assert!(canto.estado_actual == EstadoDelCanto::CantoOfrecido);
        assert!(canto.jugador_que_canto == JugadorId::Jugador2);
        assert!(canto.valor_apuesta == 3);
    }

    #[test]
    fn test_ofrecido_siguiente_canto_en_valecuatro_no_muta_estado() {
        let mut canto = Canto::new(JugadorId::Jugador1);
        canto.canto_actual = TipoCanto::Valecuatro;
        canto.estado_actual = EstadoDelCanto::CantoOfrecido;
        canto.jugador_que_canto = JugadorId::Jugador1;
        canto.valor_apuesta = 4;

        let res = canto.actualizar_respuesta(
            &JugadorId::Jugador2,
            &RespuestaJugador::SiguienteCanto,
        );

        match res {
            Err(err) => assert!(err == ErrorCanto::ErrorCantoMaximoAlcanzado),
            Ok(_) => panic!("se esperaba error de tope"),
        }

        assert!(canto.canto_actual == TipoCanto::Valecuatro);
        assert!(canto.estado_actual == EstadoDelCanto::CantoOfrecido);
        assert!(canto.jugador_que_canto == JugadorId::Jugador1);
        assert!(canto.valor_apuesta == 4);
    }

    #[test]
    fn test_ofrecido_quiero_actualiza_todo() {
        let mut canto = Canto::new(JugadorId::Jugador1);
        canto.canto_actual = TipoCanto::Retruco;
        canto.estado_actual = EstadoDelCanto::CantoOfrecido;
        canto.jugador_que_canto = JugadorId::Jugador2;
        canto.valor_apuesta = 3;

        let res = canto.actualizar_respuesta(
            &JugadorId::Jugador1,
            &RespuestaJugador::Quiero,
        );

        match res {
            Ok(RespuestaCanto::SeAcepto) => {}
            _ => panic!("se esperaba Ok(SeAcepto)"),
        }

        assert!(canto.canto_actual == TipoCanto::Retruco);
        assert!(canto.estado_actual == EstadoDelCanto::CantoAceptado);
        assert!(canto.jugador_que_canto == JugadorId::Jugador2);
        assert!(canto.valor_apuesta == 3);
    }

    #[test]
    fn test_ofrecido_no_quiero_actualiza_todo() {
        let mut canto = Canto::new(JugadorId::Jugador1);
        canto.canto_actual = TipoCanto::Retruco;
        canto.estado_actual = EstadoDelCanto::CantoOfrecido;
        canto.jugador_que_canto = JugadorId::Jugador1;
        canto.valor_apuesta = 3;

        let res = canto.actualizar_respuesta(
            &JugadorId::Jugador2,
            &RespuestaJugador::NoQuiero,
        );

        match res {
            Ok(RespuestaCanto::SeRechazo { ganador }) => {
                assert!(ganador == JugadorId::Jugador1);
            }
            _ => panic!("se esperaba Ok(SeRechazo)"),
        }

        assert!(canto.canto_actual == TipoCanto::Retruco);
        assert!(canto.estado_actual == EstadoDelCanto::CantoRechazado);
        assert!(canto.jugador_que_canto == JugadorId::Jugador1);
        assert!(canto.valor_apuesta == 2);
    }

    #[test]
    fn test_interaccion_desde_truco_hasta_vale_cuatro() {
        let mut canto = Canto::new(JugadorId::Jugador1);

        // 1. UNO canta Truco -> responde DOS con Quiero
        let res = canto.actualizar_respuesta(
            &JugadorId::Jugador2,
            &RespuestaJugador::Quiero,
        );

        match res {
            Ok(RespuestaCanto::SeAcepto) => {}
            _ => panic!("se esperaba Ok(SeAcepto)"),
        }

        assert!(canto.jugador_que_canto == JugadorId::Jugador1);

        // 2. Retruco -> responde DOS con SiguienteCanto
        let res = canto.actualizar_respuesta(
            &JugadorId::Jugador2,
            &RespuestaJugador::SiguienteCanto,
        );

        match res {
            Ok(resp) => assert!(resp == RespuestaCanto::SeCanto),
            _ => panic!("se esperaba Ok(SeCanto)"),
        }

        assert!(canto.canto_actual == TipoCanto::Retruco);
        assert!(canto.jugador_que_canto == JugadorId::Jugador2);
        assert!(canto.valor_apuesta == 3);

        // 3. Retruco -> responde UNO con Quiero
        let res = canto.actualizar_respuesta(
            &JugadorId::Jugador1,
            &RespuestaJugador::Quiero,
        );

        match res {
            Ok(RespuestaCanto::SeAcepto) => {}
            _ => panic!("se esperaba Ok(SeAcepto)"),
        }

        // 4. Vale Cuatro -> responde UNO con SiguienteCanto
        let res = canto.actualizar_respuesta(
            &JugadorId::Jugador1,
            &RespuestaJugador::SiguienteCanto,
        );

        match res {
            Ok(resp) => assert!(resp == RespuestaCanto::SeCanto),
            _ => panic!("se esperaba Ok(SeCanto)"),
        }

        assert!(canto.canto_actual == TipoCanto::Valecuatro);
        assert!(canto.jugador_que_canto == JugadorId::Jugador1);
        assert!(canto.valor_apuesta == 4);

        // 5. Vale Cuatro -> responde DOS con Quiero
        let res = canto.actualizar_respuesta(
            &JugadorId::Jugador2,
            &RespuestaJugador::Quiero,
        );

        match res {
            Ok(RespuestaCanto::SeAcepto) => {}
            _ => panic!("se esperaba Ok(SeAcepto)"),
        }
    }

    #[test]
    fn test_bloquea_respuesta_del_mismo_jugador_que_canto() {
        let mut canto = Canto::new(JugadorId::Jugador1);

        // Por defecto jugador_que_canto es JugadorId::Jugador1.
        // Si UNO intenta responderse a sí mismo, debe fallar.
        let res = canto.actualizar_respuesta(
            &JugadorId::Jugador1,
            &RespuestaJugador::Quiero,
        );

        match res {
            Err(err) => assert!(err == ErrorCanto::ErrorTurnoNoCorrespondiente),
            Ok(_) => panic!("se esperaba ErrorCanto::ErrorTurnoNoCorrespondiente"),
        }

        // Verificamos que el estado interno no haya mutado.
        assert!(canto.canto_actual == TipoCanto::Truco);
        assert!(canto.estado_actual == EstadoDelCanto::CantoOfrecido);
        assert!(canto.jugador_que_canto == JugadorId::Jugador1);
        assert!(canto.valor_apuesta == 2);
    }
}
