# 🦀 Biblioteca Personal Inteligente

## Resultado esperado

Construir una aplicación de consola capaz de gestionar una pequeña biblioteca personal.

El programa deberá permitir:

- Añadir libros.
- Listar libros.
- Buscar libros por título.
- Eliminar libros.
- Contar cuántos libros existen.
- Mostrar estadísticas simples.

## Lo aprendido que debes aplicar obligatoriamente

- Módulos (`mod`)
- Funciones públicas (`pub fn`)
- Ownership
- Borrowing
- Retorno de valores
- `String`
- `Vec<String>`
- Genéricos básicos
- Importación de funciones (`use`)

## Nueva habilidad

### Gestión de errores con Result

Rust utiliza:

```rust
Result<T, E>
```

Donde:

```rust
Ok(valor)
```

representa éxito.

Y:

```rust
Err(error)
```

representa un fallo.

### Puntos de referencia

```rust
fn dividir(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        Err(String::from("No se puede dividir por cero"))
    } else {
        Ok(a / b)
    }
}
```

## Funcionalidades mínimas

- añadir_libro
- listar_libros
- buscar_libro
- eliminar_libro
- total_libros

## Restricciones

- No utilizar `clone()` para evitar ownership.
- Un único propietario de la colección principal.
- Diseñar conscientemente cuándo mover, prestar o prestar mutablemente.

## Opciones de interfaz

- Consola tradicional.
- Consola coloreada usando `colored`.
- Exportar informe a `.txt`.
