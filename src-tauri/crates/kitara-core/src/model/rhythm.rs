//! Figuras rítmicas y aritmética exacta.
//!
//! Las duraciones se suman con fracciones y no con coma flotante. Un tresillo vale 1/3, que
//! en binario no se puede escribir, y la decisión de si un compás está lleno se toma justo
//! en ese borde: redondear ahí deja un compás diciendo que le falta algo para siempre.

use serde::{Deserialize, Serialize};

/// Figura rítmica, expresada como divisor de la redonda.
///
/// Se serializa como **número**, no como nombre de variante: es lo que espera la interfaz
/// (`4` es negra, `8` corchea) y evita una traducción extra en cada operación de edición.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[serde(into = "u16", try_from = "u16")]
#[repr(u16)]
pub enum Duration {
    /// Redonda.
    Whole = 1,
    /// Blanca.
    Half = 2,
    /// Negra.
    Quarter = 4,
    /// Corchea.
    Eighth = 8,
    /// Semicorchea.
    Sixteenth = 16,
    /// Fusa.
    ThirtySecond = 32,
    /// Semifusa.
    SixtyFourth = 64,
}

impl From<Duration> for u16 {
    fn from(duration: Duration) -> Self {
        duration as Self
    }
}

impl TryFrom<u16> for Duration {
    type Error = String;

    fn try_from(value: u16) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(Self::Whole),
            2 => Ok(Self::Half),
            4 => Ok(Self::Quarter),
            8 => Ok(Self::Eighth),
            16 => Ok(Self::Sixteenth),
            32 => Ok(Self::ThirtySecond),
            64 => Ok(Self::SixtyFourth),
            other => Err(format!("{other} no es una figura rítmica válida")),
        }
    }
}

impl Duration {
    /// Figura que corresponde al denominador de una indicación de compás.
    ///
    /// En 4/4 el denominador 4 es la negra; en 6/8, el 8 es la corchea. Los valores que no
    /// son potencia de dos válida caen en la negra, que es el supuesto más seguro.
    #[must_use]
    pub const fn from_denominator(denominator: u8) -> Self {
        match denominator {
            1 => Self::Whole,
            2 => Self::Half,
            8 => Self::Eighth,
            16 => Self::Sixteenth,
            32 => Self::ThirtySecond,
            64 => Self::SixtyFourth,
            _ => Self::Quarter,
        }
    }
}

/// Grupo irregular, por ejemplo un tresillo (3 en el espacio de 2).
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tuplet {
    /// Cuántas figuras se tocan.
    pub numerator: u8,
    /// En el espacio de cuántas.
    pub denominator: u8,
}

// ─────────────────────────────────────────────────────────── Fracción exacta

/// Fracción con aritmética exacta.
///
/// Las duraciones se suman con enteros a propósito: comprobar que un compás está bien
/// relleno es la verificación más barata y la que más fallos atrapa, y con coma flotante
/// los puntillos y los tresillos la volverían poco fiable.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fraction {
    /// Numerador.
    pub numerator: u64,
    /// Denominador. Nunca es cero.
    pub denominator: u64,
}

impl Fraction {
    /// Crea una fracción ya simplificada.
    ///
    /// # Panics
    ///
    /// Entra en pánico si el denominador es cero.
    #[must_use]
    pub fn new(numerator: u64, denominator: u64) -> Self {
        assert!(
            denominator != 0,
            "una fracción no puede tener denominador cero"
        );
        Self {
            numerator,
            denominator,
        }
        .reduced()
    }

    /// Fracción de valor cero.
    #[must_use]
    pub const fn zero() -> Self {
        Self {
            numerator: 0,
            denominator: 1,
        }
    }

    /// ¿Vale cero?
    #[must_use]
    pub const fn is_zero(self) -> bool {
        self.numerator == 0
    }

    /// La mitad del valor.
    #[must_use]
    pub fn half(self) -> Self {
        Self::new(self.numerator, self.denominator * 2)
    }

    /// Multiplica por `numerator / denominator`.
    #[must_use]
    pub fn scale(self, numerator: u64, denominator: u64) -> Self {
        Self::new(self.numerator * numerator, self.denominator * denominator)
    }

    /// Valor aproximado en coma flotante. Sólo para mostrar, nunca para comparar.
    #[must_use]
    pub fn as_f64(self) -> f64 {
        self.numerator as f64 / self.denominator as f64
    }

    fn reduced(self) -> Self {
        let divisor = gcd(self.numerator, self.denominator).max(1);
        Self {
            numerator: self.numerator / divisor,
            denominator: self.denominator / divisor,
        }
    }
}

impl std::ops::Add for Fraction {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self::new(
            self.numerator * other.denominator + other.numerator * self.denominator,
            self.denominator * other.denominator,
        )
    }
}

impl Ord for Fraction {
    /// Compara en cruz, sin pasar por coma flotante.
    ///
    /// No se puede derivar: `derive(Ord)` compararía primero el numerador, y entonces 1/2
    /// saldría menor que 1/3. Y `as_f64` no sirve para esto, como dice su propia
    /// documentación: es justo lo que vuelve poco fiables los puntillos y los tresillos
    /// en el borde del compás, que es donde importa saber si está lleno.
    ///
    /// La multiplicación se hace en `u128` porque dos denominadores grandes —y con
    /// tresillos anidados se hacen grandes— desbordarían `u64` al cruzarlos.
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let izquierda = u128::from(self.numerator) * u128::from(other.denominator);
        let derecha = u128::from(other.numerator) * u128::from(self.denominator);
        izquierda.cmp(&derecha)
    }
}

impl PartialOrd for Fraction {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

fn gcd(a: u64, b: u64) -> u64 {
    if b == 0 {
        a
    } else {
        gcd(b, a % b)
    }
}

/// Propiedades de la aritmética de compases.
///
/// Las pruebas por ejemplo cubren los casos que a uno se le ocurren, y los fallos de ritmo
/// están justo en los que no: tresillos dentro de puntillos, divisores que no se simplifican
/// redondo, sumas que caen exactamente en el borde del compás. Aquí se comprueban las leyes
/// que tienen que cumplirse para cualquier figura, y proptest busca el contraejemplo.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod propiedades {
    use super::Fraction;
    use proptest::prelude::*;

    /// Fracciones con numerador y denominador manejables, para que sumar no desborde.
    fn fraccion() -> impl Strategy<Value = Fraction> {
        (0u64..1_000, 1u64..1_000).prop_map(|(num, den)| Fraction::new(num, den))
    }

    proptest! {
        #[test]
        fn simplificar_no_cambia_el_valor(num in 0u64..100_000, den in 1u64..100_000) {
            let f = Fraction::new(num, den);
            // En cruz, que es como se compara sin perder exactitud.
            prop_assert_eq!(
                u128::from(f.numerator) * u128::from(den),
                u128::from(num) * u128::from(f.denominator)
            );
        }

        #[test]
        fn la_figura_repetida_tantas_veces_como_su_divisor_llena_la_redonda(divisor in 1u64..=64) {
            // Es la ley que hace falta para saber si un compás está completo: tres
            // tresillos tienen que dar exactamente uno, no 0,99999.
            let figura = Fraction::new(1, divisor);
            let total = (0..divisor).fold(Fraction::zero(), |acc, _| acc + figura);
            prop_assert_eq!(total, Fraction::new(1, 1));
        }

        #[test]
        fn sumar_da_igual_en_cualquier_orden(a in fraccion(), b in fraccion()) {
            prop_assert_eq!(a + b, b + a);
        }

        #[test]
        fn sumar_tres_da_igual_como_se_agrupen(a in fraccion(), b in fraccion(), c in fraccion()) {
            prop_assert_eq!((a + b) + c, a + (b + c));
        }

        #[test]
        fn anadir_algo_positivo_siempre_sube(a in fraccion(), b in fraccion()) {
            prop_assume!(b > Fraction::zero());
            prop_assert!(a + b > a);
        }

        #[test]
        fn anadir_cero_no_mueve_nada(a in fraccion()) {
            prop_assert_eq!(a + Fraction::zero(), a);
        }

        #[test]
        fn el_orden_decide_siempre_y_una_sola_cosa(a in fraccion(), b in fraccion()) {
            // Sin esto, `is_full` podría decir que un compás no está lleno y tampoco
            // incompleto, que es lo que pasaba comparando en coma flotante.
            let menor = a < b;
            let igual = a == b;
            let mayor = a > b;
            prop_assert_eq!(u8::from(menor) + u8::from(igual) + u8::from(mayor), 1);
        }

        #[test]
        fn la_mitad_sumada_dos_veces_devuelve_el_entero(a in fraccion()) {
            // Es la cuenta del puntillo: cada uno añade la mitad de lo acumulado.
            prop_assert_eq!(a.half() + a.half(), a);
        }
    }
}
