# `perpetual_royalties` — regalías de reventa

Registra piezas con aval comunitario y cobra una regalía a la artesana original cada vez que la
pieza se revende **por este contrato**. El Tequio (aporte comunitario) solo existe en reventas
([ADR-004](../../docs/adr/ADR-004-PAGOS-EN-PESOS-SIN-BILLETERA.md), D10); nunca se cobra en el
registro del lote.

## Qué se guarda

| Campo | Tipo | Contenido |
|---|---|---|
| `item_id` | `BytesN<32>` | Identificador de la pieza |
| `original_artisan` | `Address` | Dirección que recibe la regalía |
| `current_owner` | `Address` | Dueño actual |
| `community_seal` | `Address` | Cuenta del grupo que avala la pieza |
| `provenance_attestation_uid` | `BytesN<32>` | UID de la atestación de origen (Attest Protocol) |
| `created_at` | `u64` | Fecha del registro |

No hay campo `title`: la descripción de la pieza vive fuera de la cadena. Un texto libre podría
guardar un nombre y en la cadena ya no se puede borrar.

## Funciones

| Función | Quién firma | Qué hace |
|---|---|---|
| `register_heritage_item(item_id, artisan, community_seal, uid)` | La artesana **y** el sello de la comunidad | Registra la pieza; el dueño inicial es la artesana |
| `execute_secondary_sale(item_id, buyer, payment_token, sale_price)` | El comprador **y** el dueño actual | Reparte 10 % de regalía, 2 % de Tequio y el resto al vendedor; el comprador pasa a ser dueño en el mismo paso |
| `transfer_with_artisan_consent(item_id, new_owner, receipt_hash)` | El dueño actual, el nuevo dueño **y** la artesana original | Cambia de dueño sin mover tokens y sin Tequio |
| `set_allowed_token(caller, payment_token, allowed)` | El admin | Permite o bloquea un token de pago |
| `get_item(item_id)` | Nadie | Consulta pública |
| `upgrade(caller, new_wasm_hash)` | El admin | Cambia el código del contrato |

Los porcentajes (`ARTISAN_ROYALTY_BPS = 1_000`, `TEQUIO_COMMUNAL_BPS = 200`) deben coincidir con
[`src/config/protocolFees.ts`](../../src/config/protocolFees.ts).

## Reglas de seguridad

- **Token de pago en lista blanca.** Sin `set_allowed_token`, la reventa falla con `TokenNotAllowed`:
  nadie puede "pagar" la regalía con un token que él mismo creó.
- **La regalía no se desvía nunca.** Primero se verifica el saldo del comprador (`InsufficientFunds`).
  Si la artesana, la comunidad o el vendedor no pueden recibir el token, toda la reventa falla con
  `RecipientCannotReceive` y la red revierte todo: no se mueve nada y el dueño no cambia. El contrato
  no acumula saldo.
- **Solo una reventa con regalía cambia al dueño.** `execute_secondary_sale` actualiza
  `current_owner` en el mismo paso en que paga. Una reventa por fuera no cambia al dueño en el
  pasaporte.
- **Traspaso con consentimiento.** `transfer_with_artisan_consent` sirve cuando la regalía se pagó en
  efectivo o cuando la artesana acepta un cambio de manos sin regalía (trueque o regalo). `receipt_hash`
  es solo la huella de un comprobante: nunca nombres, montos ni texto libre. **No lleva Tequio**: un
  pago en efectivo a la comunidad no se puede comprobar en la cadena, así que no se simula. Es una
  pregunta abierta para la asamblea, no para el equipo.
- **Una firma por cuenta.** Si la artesana es también la dueña actual (regalo o trueque), o si la pieza
  vuelve a sus manos, el contrato no le pide la firma dos veces: Soroban rechaza dos `require_auth`
  sobre la misma dirección en una misma llamada, así que una sola firma cubre los dos papeles.
- **Aritmética comprobada.** La regalía y el Tequio se calculan con `checked_mul` y `checked_div`. Si un
  precio es tan grande que `precio * puntos base` no cabe en `i128`, la reventa falla con
  `AmountTooLarge` en vez de cobrar un monto equivocado. La división trunca hacia abajo (mismo
  redondeo de siempre) y un precio donde la regalía quedaría en 0 se rechaza con
  `InvalidResalePrice`.

## Eventos e historial de dueños

| Evento | Temas | Datos |
|---|---|---|
| Registro | `("artisan", "reg")` | `item_id` |
| Reventa | `("resale", "complete")` | `(item_id, vendedor, comprador, regalía)` |
| Traspaso con consentimiento | `("consent", "transfer")` | `(item_id, dueño anterior, nuevo dueño, receipt_hash)` |
| Token permitido | `("token", "allowed")` | `(payment_token, allowed)` |

Los nodos RPC guardan los eventos pocos días, así que **la cadena de dueños no siempre se puede
reconstruir**. Si la app no puede reconstruirla, muestra solo el dueño actual (`get_item`) y no
inventa historial. Para conservar el historial, un servicio tiene que copiar los eventos a su propia
base de datos mientras están disponibles.

## Constructor y `upgrade`

- El contrato se inicializa con `__constructor(admin, communal_treasury)`: el despliegue y la
  inicialización son una sola transacción. Ya no existe `initialize`.
- `upgrade` deja al `admin` cambiar el código del contrato. En testnet el `admin` es una sola cuenta;
  **antes de mainnet debe ser una cuenta multifirma**: quien controla el `admin` puede cambiar el
  código del contrato que reparte el dinero de la artesana.

## Cómo probarlo

```bash
cd contracts
cargo fmt --all
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

Las pruebas cubren: registro con las dos firmas, reparto 10 %/2 %, evento de reventa con vendedor,
comprador y regalía, token fuera de la lista, comprador sin saldo, receptor que no puede recibir (sin
mover saldos ni cambiar de dueño), traspaso con consentimiento (con y sin la firma de la artesana,
también cuando la artesana es la dueña actual y su única firma cubre los dos papeles), redondeo del
reparto, precio que desborda `i128`, autoventa y `upgrade` solo para el admin.

## Límites

- La regalía solo aplica a reventas que pasan por este contrato. Una reventa física fuera de la
  cadena no se puede obligar desde aquí; para eso se necesita un contrato escrito con el comprador.
- El contrato está desplegado en testnet con la versión anterior: el redespliegue lo hace un
  mantenedor después de fusionar el cambio.
