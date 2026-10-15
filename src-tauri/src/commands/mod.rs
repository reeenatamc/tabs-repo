//! Los comandos que la interfaz puede invocar, agrupados por lo que hacen.
//!
//! Todos son adaptadores finos: desempaquetan argumentos, llaman al dominio y traducen el
//! error. Si uno crece más de unas pocas líneas, la regla que le creció dentro pertenece a
//! [`kitara_core`], donde se puede probar sin montar una aplicación.

// Tauri deserializa los argumentos de los comandos por valor; recibirlos por referencia no
// es una opción, así que este lint no aplica a este módulo.
#![allow(clippy::needless_pass_by_value)]

pub mod arrange;
pub mod library;
pub mod practice;
pub mod session;
pub mod soundfonts;
