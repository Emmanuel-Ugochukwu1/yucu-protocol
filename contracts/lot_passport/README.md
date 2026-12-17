# `lot_passport` — pasaporte digital del lote

Guarda lo mínimo para que un QR pruebe que un lote existe y quién lo registró. En la cadena no va
ningún dato personal: el productor es su dirección `G…`, y su nombre, su teléfono y su comunidad
exacta viven fuera de la cadena, con consentimiento ([ADR-004](../../docs/adr/ADR-004-PAGOS-EN-PESOS-SIN-BILLETERA.md), D5).

## Qué se guarda

| Campo | Tipo | Contenido |
|---|---|---|
| `code` | `String` | Folio con formato fijo `PREFIJO-NÚMERO` |
| `producer` | `Address` | Dirección del productor o la artesana (nunca un nombre) |
| `location` | `u32` | Clave de municipio del INEGI, de la lista cerrada |
| `category` | `u32` | Código de categoría de la lista cerrada |
| `variety` | `u32` | Código de variedad de la lista cerrada |
| `volume_range` | `u32` | Código de rango de volumen (nunca kilos exactos) |
| `photo_hash` | `BytesN<32>` | SHA-256 de la foto (la foto vive fuera de la cadena) |
| `lab_cert_hash` | `Option<BytesN<32>>` | SHA-256 del dictamen; `None` hasta certificar |
| `certification_score`, `registered_at`, `certified`, `certified_at` | — | Estado del lote |

Ningún campo guarda montos ni texto libre.

### Listas cerradas

Un valor fuera de la lista se rechaza (`InvalidLocation`, `InvalidCategory`, `InvalidVariety`,
`InvalidVolumeRange`).

`location` usa la **clave geoestadística oficial del INEGI**: 5 cifras, 2 de la entidad federativa y
3 del municipio (Oaxaca es `20`). Yucu no lleva una numeración propia que mantener aparte: la clave
que se guarda es la misma que publica el INEGI.

| `location` (clave INEGI) | Municipio |
|---|---|
| `20026` | Chalcatongo de Hidalgo |
| `20210` | San Juan Ñumí |
| `20269` | San Miguel el Grande |
| `20397` | Heroica Ciudad de Tlaxiaco |
| `20500` | Santiago Yosondúa |

Fuente: **INEGI, Catálogo Único de Claves Geoestadísticas**,
<https://www.inegi.org.mx/servicios/catalogounico.html>. Las claves de arriba se consultaron en el
servicio oficial <https://gaia.inegi.org.mx/wscatgeo/v2/mgem/20> (municipios de Oaxaca) el 16 de
diciembre de 2026. Para agregar un municipio se copia su clave de esa fuente; no se inventan claves.

| `category` | Categoría |
|---|---|
| 1 | Café |
| 2 | Miel |
| 3 | Maíz |
| 4 | Jitomate |
| 5 | Sombrero de palma |
| 6 | Textil |
| 7 | Pulque |
| 8 | Barro |

| `variety` | Variedad |
|---|---|
| 0 | Sin especificar (queda vacía; no se inventa) |
| 1 | Multifloral |
| 2 | Criollo |
| 3 | Telar de cintura |
| 4 | Bordado |
| 5 | Tejido de palma |
| 6 | Barro vidriado |
| 7 | Agave |

| `volume_range` | Rango |
|---|---|
| 1 | Menos de 10 kg o piezas |
| 2 | De 10 a 50 |
| 3 | De 50 a 100 |
| 4 | Más de 100 |

### Folio (`code`)

`PREFIJO-NÚMERO`: de 2 a 6 letras mayúsculas `A-Z`, un guion y de 1 a 6 cifras. Cualquier otra cosa
se rechaza con `InvalidCode`. Así un folio no puede llevar un nombre.

## Funciones y quién firma

| Función | Quién firma | Qué hace |
|---|---|---|
| `register_lot(caller, code, producer, …)` | El certificador **y** el productor | Registra el lote sin certificar. La firma del productor es su consentimiento y la prueba de su autoría |
| `certify_lot(caller, code, lab_cert_hash, score)` | El certificador | Ancla el dictamen y marca el lote como certificado |
| `revoke_certification(caller, code)` | El certificador o el admin | Deja el lote sin certificar (por ejemplo, si se filtró la llave del certificador) |
| `extend_lot_ttl(code)` | Nadie (cualquiera puede pagar la extensión) | Alarga la vida del lote para que su QR siga verificándose |
| `get_lot(code)` | Nadie | Consulta pública |
| `set_certifier(caller, new_certifier)` | El admin | Cambia el nodo certificador sin redesplegar |
| `upgrade(caller, new_wasm_hash)` | El admin | Cambia el código del contrato |

El admin no registra lotes ni certifica: solo administra. El certificador no puede cambiar el código
ni cambiar al certificador; para eso está el admin.

## Constructor y `upgrade`

- El contrato se inicializa con `__constructor(admin, certifier)`: el despliegue y la inicialización
  son una sola transacción, así que nadie puede llamar a `initialize` primero. Ya no existe
  `initialize`.
- `upgrade` deja al `admin` cambiar el código del contrato. Sin esa función, cada corrección obliga a
  desplegar un contrato nuevo y los lotes ya registrados se quedan en el viejo: sus QR dejan de
  verificarse.
- En testnet el `admin` es una sola cuenta. **Antes de mainnet debe ser una cuenta multifirma**: quien
  controla el `admin` puede cambiar el código de un contrato que guarda el pasaporte de los lotes.

## TTL

Un lote sin cambios expira y su QR deja de verificarse. `extend_lot_ttl` alarga el TTL (umbral
100 000 ledgers, extensión a 500 000). No cambia ningún dato, por eso no pide firma: el servidor o un
estudiante pueden pagar la extensión por la comunidad.

## Cómo probarlo

```bash
cd contracts
cargo fmt --all
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

Las pruebas cubren, entre otras cosas: registro sin la firma del productor (autorización selectiva,
sin `mock_all_auths`), claves de municipio que no están en la lista (incluida una clave válida del
INEGI de otro municipio y la numeración vieja de Yucu), una prueba que fija las claves oficiales para
que nadie las cambie sin volver a la fuente, folios inválidos, extensión del TTL, revocación de la
certificación y `upgrade` solo para el admin.

## Límites

- Este contrato no despliega nada por sí solo: el redespliegue lo hace un mantenedor.
- La app todavía usa el adaptador simulado de `src/core/chain/`; nada de esto se presenta como
  producción ni como auditoría.
