#[derive(Debug, Clone)]
struct Vuelo {
    id: String,
    altitud: u32, // Este será nuestra clave (key)
}

struct Nodo {
    vuelo: Vuelo,
    izquierdo: Option<Box<Nodo>>,
    derecho: Option<Box<Nodo>>,
    altura: i32,
}

impl Nodo {
    fn nuevo(vuelo: Vuelo) -> Self {
        Nodo {
            vuelo,
            izquierdo: None,
            derecho: None,
            altura: 1,
        }
    }
}

// --- UTILIDADES DE BALANCEO (NO MODIFICAR) ---

fn obtener_altura(nodo: &Option<Box<Nodo>>) -> i32 {
    nodo.as_ref().map_or(0, |n| n.altura)
}

fn actualizar_altura(nodo: &mut Nodo) {
    nodo.altura = 1 + std::cmp::max(
        obtener_altura(&nodo.izquierdo),
        obtener_altura(&nodo.derecho),
    );
}

fn obtener_balance(nodo: &Nodo) -> i32 {
    obtener_altura(&nodo.izquierdo) - obtener_altura(&nodo.derecho)
}

// FASE 1: Análisis de Seguridad y Propiedad
// Antes de modificar el radar, debes entender cómo Rust protege los datos:

// 1 - Documentación de Memoria: Explica en el código base qué ocurre con 
// la propiedad (ownership) cuando se usa Option::take() dentro de las rotaciones:

// En Rust, un Box<Nodo> posee la propiedad (ownership) de los datos en el montón (heap). 
// Dentro de las rotaciones, no podemos simplemente mover un nodo si solo tenemos una referencia mutable. 
// Option::take() "extrae" el valor del Option, dejando un None en su lugar. 
// Esto permite transferir la propiedad del nodo a una variable local 
// para reestructurar el árbol sin violar las reglas del Borrow Checker.

// 2 - Prueba de Escritorio: Dibuja el árbol AVL resultante tras insertar vuelos con las siguientes altitudes: 
// [5000, 3000, 2000, 4000, 3500, 6000]. 
// Identifica el tipo de rotación (Simple o Doble) realizada en cada paso crítico:

// Insertar 5000 y 3000: Árbol simple.
// Insertar 2000: El nodo 5000 se desbalancea (Balance = 2). 
// Se realiza una Rotación Simple a la Derecha en 5000.  
// Resultado: Raíz(3000) -> Izq(2000), Der(5000).
// Insertar 4000: Se añade a la izquierda de 5000.
// Insertar 3500: El nodo 5000 se desbalancea de nuevo (Balance = 2). 
// Como 3500 es menor que su padre (4000), es un caso Izquierda-Izquierda respecto a 5000. 
// Se realiza una Rotación Simple a la Derecha sobre el nodo 5000.  
// Resultado: Raíz(3000) -> Izq(2000), Der(4000) -> [Izq(3500), Der(5000)].
// Insertar 6000: Se añade a la derecha de 5000. El árbol permanece balanceado.

// 3 - Concepto de Box: ¿Por qué usamos Box<Nodo> en lugar de Nodo directamente dentro de la estructura? 
// Explica la relación con el tamaño en memoria en tiempo de compilación:

// Usamos Box<Nodo> porque Rust necesita conocer el tamaño de una estructura en tiempo de compilación. 
// Si Nodo contuviera un Nodo directamente, el tamaño sería infinito (recursivo). 
// Box es un puntero inteligente que vive en el stack y tiene un tamaño fijo, 
// mientras que los datos reales residen en el heap.

fn rotar_derecha(mut y: Box<Nodo>) -> Box<Nodo> {
    let mut x = y.izquierdo.take().expect("Error de radar");
    y.izquierdo = x.derecho.take();
    actualizar_altura(&mut y);
    x.derecho = Some(y);
    actualizar_altura(&mut x);
    x
}

fn rotar_izquierda(mut x: Box<Nodo>) -> Box<Nodo> {
    let mut y = x.derecho.take().expect("Error de radar");
    x.derecho = y.izquierdo.take();
    actualizar_altura(&mut x);
    y.izquierdo = Some(x);
    actualizar_altura(&mut y);
    y
}

// --- FUNCIÓN DE INSERCIÓN ---

fn insertar(nodo_opt: Option<Box<Nodo>>, vuelo: Vuelo) -> Box<Nodo> {
    let altitud_objetivo = vuelo.altitud;


    let mut nodo = match nodo_opt {
        None => return Box::new(Nodo::nuevo(vuelo)),
        Some(n) => n,
    };

    if altitud_objetivo < nodo.vuelo.altitud {
        nodo.izquierdo = Some(insertar(nodo.izquierdo.take(), vuelo));
    } else if altitud_objetivo > nodo.vuelo.altitud {
        nodo.derecho = Some(insertar(nodo.derecho.take(), vuelo));
    } else {
        return nodo; 
    }

    actualizar_altura(&mut nodo);
    let balance = obtener_balance(&nodo);

    // Caso Izquierda-Izquierda
    if balance > 1 && altitud_objetivo < nodo.izquierdo.as_ref().unwrap().vuelo.altitud {
        return rotar_derecha(nodo);
    }
    // Caso Derecha-Derecha
    if balance < -1 && altitud_objetivo > nodo.derecho.as_ref().unwrap().vuelo.altitud {
        return rotar_izquierda(nodo);
    }
    // Caso Izquierda-Derecha
    if balance > 1 && altitud_objetivo > nodo.izquierdo.as_ref().unwrap().vuelo.altitud {
        let hijo_izq = nodo.izquierdo.take().unwrap();
        nodo.izquierdo = Some(rotar_izquierda(hijo_izq));
        return rotar_derecha(nodo);
    }
    // Caso Derecha-Izquierda
    if balance < -1 && altitud_objetivo < nodo.derecho.as_ref().unwrap().vuelo.altitud {
        let hijo_der = nodo.derecho.take().unwrap();
        nodo.derecho = Some(rotar_derecha(hijo_der));
        return rotar_izquierda(nodo);
    }

    nodo
}

// FASE 2: Localización de Vuelos
// Implementa una función para encontrar un vuelo específico por su altitud.

fn buscar_vuelo(nodo: &Option<Box<Nodo>>, altitud: u32) -> Option<&Vuelo> {
    match nodo {
        None => None,
        Some(n) => {
            if altitud == n.vuelo.altitud {
                Some(&n.vuelo)
            } else if altitud < n.vuelo.altitud {
                buscar_vuelo(&n.izquierdo, altitud)
            } else {
                buscar_vuelo(&n.derecho, altitud)
            }
        }
    }
}

// FASE 3: Descenso y Aterrizaje (Eliminación)
// Cuando un avión aterriza, debe ser removido del árbol de altitud. Esta es la operación más crítica.

// Función Auxiliar
fn extraer_maximo(mut nodo: Box<Nodo>) -> (Box<Nodo>, Option<Box<Nodo>>) {
    match nodo.derecho.take() {
        None => {
            let hijo_izquierdo = nodo.izquierdo.take();
            (nodo, hijo_izquierdo)
        }
        Some(der) => {
            let (max, nuevo_derecho) = extraer_maximo(der);
            nodo.derecho = nuevo_derecho;
            actualizar_altura(&mut nodo);
            (max, Some(nodo))
        }
    }
}

fn eliminar_vuelo(nodo_opt: Option<Box<Nodo>>, altitud: u32) -> Option<Box<Nodo>> {
    let mut nodo = match nodo_opt {
        None => return None,
        Some(n) => n,
    };

    if altitud < nodo.vuelo.altitud {
        nodo.izquierdo = eliminar_vuelo(nodo.izquierdo.take(), altitud);
    } else if altitud > nodo.vuelo.altitud {
        nodo.derecho = eliminar_vuelo(nodo.derecho.take(), altitud);
    } else {
        if nodo.izquierdo.is_none() {
            return nodo.derecho; 
        } else if nodo.derecho.is_none() {
            return nodo.izquierdo; 
        } else {
            let izq = nodo.izquierdo.take().unwrap();
            let (predecesor, nuevo_izquierdo) = extraer_maximo(izq);
            
            nodo.vuelo = predecesor.vuelo;
            nodo.izquierdo = nuevo_izquierdo;
        }
    }

    actualizar_altura(&mut nodo);

    let balance = obtener_balance(&nodo);

    if balance > 1 {
        let balance_izq = obtener_balance(nodo.izquierdo.as_ref().unwrap());
        if balance_izq >= 0 {
            return Some(rotar_derecha(nodo));
        } else {
            let hijo_izq = nodo.izquierdo.take().unwrap();
            nodo.izquierdo = Some(rotar_izquierda(hijo_izq));
            return Some(rotar_derecha(nodo));
        }
    }

    if balance < -1 {
        let balance_der = obtener_balance(nodo.derecho.as_ref().unwrap());
        if balance_der <= 0 {
            // Rotación Simple Izquierda
            return Some(rotar_izquierda(nodo));
        } else {
            // Rotación Doble (Derecha-Izquierda)
            let hijo_der = nodo.derecho.take().unwrap();
            nodo.derecho = Some(rotar_derecha(hijo_der));
            return Some(rotar_izquierda(nodo));
        }
    }

    Some(nodo)
}

// FASE 4: Alerta de Colisión
// Elige UNA de las siguientes funciones avanzadas:
// Opción A (Alerta de Proximidad):
// Cuenta cuántos aviones están volando peligrosamente cerca (en un rango de altitud dado).

fn vuelos_en_rango(nodo: &Option<Box<Nodo>>, min: u32, max: u32) -> usize {
    match nodo {
        None => 0,
        Some(n) => {
            let mut cuenta = 0;
            if n.vuelo.altitud >= min && n.vuelo.altitud <= max {
                cuenta = 1;
            }
            
            // Optimización: No buscar en subárboles fuera de rango
            if n.vuelo.altitud > min {
                cuenta += vuelos_en_rango(&n.izquierdo, min, max);
            }
            if n.vuelo.altitud < max {
                cuenta += vuelos_en_rango(&n.derecho, min, max);
            }
            cuenta
        }
    }
}

fn main() {
    let mut radar: Option<Box<Nodo>> = None;
    
    // Simulación de entrada de vuelos
    let datos = vec![
        ("AV123", 5000), ("UA456", 3000), ("IB101", 2000),
        ("AF999", 4000), ("TA222", 3500), ("AM777", 6000),
    ];

    for (id, alt) in datos {
        let v = Vuelo { id: id.to_string(), altitud: alt };
        radar = Some(insertar(radar.take(), v));
    }

    println!("--- Radar de Control Aéreo (AVL) ---");
    // Aquí el estudiante debe invocar sus funciones de búsqueda y eliminación

    if let Some(v) = buscar_vuelo(&radar, 4000) {
        println!("Vuelo encontrado: ID {} a {} pies.", v.id, v.altitud);
    }

    let proximos = vuelos_en_rango(&radar, 3000, 4500);
    println!("Alerta: {} aviones detectados entre 3000 y 4500 pies.", proximos);

    println!("El vuelo IB101 (2000 pies) ha aterrizado.");
    radar = eliminar_vuelo(radar.take(), 2000);

    if buscar_vuelo(&radar, 2000).is_none() {
        println!("Confirmación: Espacio aéreo liberado a 2000 pies.");
    }
}