use rand::seq::SliceRandom;

use crate::modelos::carta::{Carta, NUMEROS, Palo};


#[derive(Debug)]
pub struct Mazo {
    cartas: Vec<Carta>
}

impl Mazo { 
    /// Genera un mazo español de 40 cartas y las mezcla aleatoriamente.
    pub fn new() -> Mazo {
        let mut mazo = Mazo {
            cartas: Vec::new(),
        };

        mazo.reiniciar_y_barajar();

        mazo
    }

    /// Reinicia el mazo, reconstruyendo las 40 cartas españolas
    /// y mezclándolas aleatoriamente
    pub fn reiniciar_y_barajar(&mut self) {
        self.cartas.clear();

        let palos = [
            Palo::Espada,
            Palo::Basto,
            Palo::Oro,
            Palo::Copa,
        ];

        for palo in palos {
            for numero in NUMEROS {
                self.cartas.push(Carta::new(palo, numero));
            }
        }

        self.cartas.shuffle(&mut rand::rng());
    }

    /// Toma la carta superior del mazo y la retorna,
    /// quitándola del mazo
    pub fn tomar_carta(&mut self) -> Option<Carta> {
        self.cartas.pop()
    }
}

#[cfg(test)]
mod tests {
    use crate::modelos::mazo::Mazo;


    #[test]
    fn new_crea_40_cartas() {
        let mazo = Mazo::new();
        assert_eq!(mazo.cartas.len(), 40);
    }

    #[test]
    fn new_crea_cartas_distintas() {
        let mazo = Mazo::new();

        for i in 0..mazo.cartas.len() {
            for j in (i + 1)..mazo.cartas.len() {
                assert_ne!(mazo.cartas[i], mazo.cartas[j]);
            }
        }
    }

    #[test]
    fn tomar_carta_retorna_la_carta_superior() {
        let mut mazo = Mazo::new();
        let carta_superior = mazo.cartas.last().unwrap().clone();

        assert_eq!(mazo.tomar_carta(), Some(carta_superior));
    }

    #[test]
    fn tomar_carta_la_elimina_del_mazo() {
        let mut mazo = Mazo::new();
        let carta_superior = mazo.cartas.last().unwrap().clone();

        mazo.tomar_carta();

        assert_eq!(mazo.cartas.len(), 39);
        assert!(!mazo.cartas.contains(&carta_superior));
    }
}
