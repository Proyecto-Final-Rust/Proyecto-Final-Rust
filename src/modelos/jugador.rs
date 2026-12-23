use poise::serenity_prelude::UserId;

use crate::modelos::carta::Carta;

#[derive(PartialEq, Debug)]
pub enum ErrorJugador{
    CantidadDeCartasInvalidas
}

#[derive(Debug, PartialEq, Clone, Copy)]
enum SlotCarta {
    Uno,
    Dos,
    Tres 
}

#[derive(Debug, PartialEq, Copy, Clone)]
struct CartaEnMano {
    slot: SlotCarta,
    carta: Carta,
    fue_jugada: bool
}

#[derive(Debug)]
pub struct Jugador {
    id: UserId,
    nombre: String,
    puntos: u8,
    mano: [Option<CartaEnMano>; 3]
}

impl Jugador {
    /// Constructor de Jugador
    pub fn new(id: UserId, nombre: String) -> Jugador {
        return Jugador {
            id,
            nombre,
            puntos: 0,
            mano: [None; 3]
        }
    }

    /// Agrega puntos al jugador
    ///
    /// # Arguments
    ///
    /// * `cantidad` - Cantidad de puntos que se agregarán
    ///
    /// # Returns
    ///
    /// Devuelve el total de puntos acumulados por el jugador
    pub fn sumar_puntos(&mut self, cantidad: u8) -> u8 {
        self.puntos += cantidad;
        self.puntos
    }

    /// Reparte cartas al jugador
    ///
    /// # Arguments
    ///
    /// * `cartas` - Las 3 cartas que recibirá el jugador
    pub fn repartir_cartas(&mut self, cartas: Vec<Carta>) -> Result<(), ErrorJugador> {
        if cartas.len() != 3 {
            return Err(ErrorJugador::CantidadDeCartasInvalidas);
        }

        let c1 = CartaEnMano { slot: SlotCarta::Uno, carta: cartas[0], fue_jugada: false };
        let c2 = CartaEnMano { slot: SlotCarta::Dos, carta: cartas[1], fue_jugada: false };
        let c3 = CartaEnMano { slot: SlotCarta::Tres, carta: cartas[2], fue_jugada: false };

        self.mano = [Some(c1), Some(c2), Some(c3)];
        Ok(())
    }

    pub fn get_id(&self) -> &UserId {
        &self.id
    }

    pub fn puntos(&self) -> u8 {
        self.puntos
    }
}


#[cfg(test)]
mod tests {
    use poise::serenity_prelude::UserId;

use crate::modelos::{carta::{Carta, Palo}, jugador::{ErrorJugador, Jugador}};

    #[test]
    fn crear_jugar_inicializa_puntos_en_cero() {
        let jugador = Jugador::new(UserId::new(1), "Jugador".to_string());
        assert_eq!(jugador.puntos, 0);
    }

    #[test]
    fn sumar_puntos_retorna_total() {
        let mut jugador = Jugador::new(UserId::new(1), "Jugador".to_string());
        let total = jugador.sumar_puntos(10);
        assert_eq!(total, 10);
    }

    #[test]
    fn test_repartir_cartas() {
        let mut jugador = Jugador::new(UserId::new(1), "Jugador".to_string());
        let carta1 = Carta::new(Palo::Espada, 2);
        let carta2 = Carta::new(Palo::Copa, 4);
        let carta3 = Carta::new(Palo::Oro, 7);
        let cartas = vec![carta1.clone(), carta2.clone(), carta3.clone()];

        jugador.repartir_cartas(cartas).unwrap();

        assert_eq!(jugador.mano.len(), 3);
        assert_eq!(jugador.mano[0].unwrap().carta, carta1);
        assert_eq!(jugador.mano[1].unwrap().carta, carta2);
        assert_eq!(jugador.mano[2].unwrap().carta, carta3);
    }

    #[test]
    fn test_repartir_menos_de_3_cartas_retorna_error() {
        let mut jugador = Jugador::new(UserId::new(1), "Jugador".to_string());
        let carta1 = Carta::new(Palo::Espada, 2);
        let carta2 = Carta::new(Palo::Copa, 4);
        let cartas = vec![carta1.clone(), carta2.clone()];

        let resultado = jugador.repartir_cartas(cartas);

        assert!(resultado.is_err());
        assert_eq!(resultado.unwrap_err(), ErrorJugador::CantidadDeCartasInvalidas);
        assert!(jugador.mano.iter().all(|c| c.is_none()));
    }

    #[test]
    fn test_repartir_mas_de_3_cartas_retorna_error() {
        let mut jugador = Jugador::new(UserId::new(1), "Jugador".to_string());
        let carta1 = Carta::new(Palo::Espada, 2);
        let carta2 = Carta::new(Palo::Copa, 4);
        let carta3 = Carta::new(Palo::Oro, 7);
        let carta4 = Carta::new(Palo::Basto, 6);
        let cartas = vec![carta1, carta2, carta3, carta4];

        let resultado = jugador.repartir_cartas(cartas);

        assert!(resultado.is_err());
        assert_eq!(resultado.unwrap_err(), ErrorJugador::CantidadDeCartasInvalidas);
        assert!(jugador.mano.iter().all(|c| c.is_none()));
    }
}
