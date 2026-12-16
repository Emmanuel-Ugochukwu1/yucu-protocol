# Revisión de textos: ventana de inicio de sesión

Revisé la ventana `RaizAuthModal` (`src/components/RaizAuthModal.tsx`, rama `main`), que es donde productores, artesanos, estudiantes y compradores entran a Yucu. La revisión se hizo **solo desde el código**: abrí la demo `https://yucu-protocol.vercel.app` en un navegador de escritorio, pero en la versión desplegada no encontré un botón que abriera esta ventana, así que no pude verla en pantalla. El ancho de 360 px se tomó como referencia para juzgar la extensión de cada texto. Fecha: 16 de diciembre de 2026.

En la tabla, `L122` enlaza a la línea 122 real del archivo en `main`. Los problemas usan solo las cinco categorías pedidas: `larga`, `palabra técnica`, `inglés`, `afirmación sin pruebas` y `acción poco clara`. La ventana trata a la persona de «tú» (`Selecciona tu Rol`, `Tu huella`), así que todas las propuestas usan «tú».

| Line | Current text | Problem | Proposal |
|---|---|---|---|
| [L122](https://github.com/Open-Hub-Tec/yucu-protocol/blob/main/src/components/RaizAuthModal.tsx#L122) | `Identidad Yucu` | acción poco clara | `Entrar a tu cuenta` |
| [L123](https://github.com/Open-Hub-Tec/yucu-protocol/blob/main/src/components/RaizAuthModal.tsx#L123) | `Inicio de sesión de prueba: el código OTP es fijo y las cuentas Stellar no son reales.` | palabra técnica | `Esta es una prueba. El código siempre es el mismo.` |
| [L125](https://github.com/Open-Hub-Tec/yucu-protocol/blob/main/src/components/RaizAuthModal.tsx#L125) | `Sin Contraseñas` | palabra técnica | `Sin claves` |
| [L128](https://github.com/Open-Hub-Tec/yucu-protocol/blob/main/src/components/RaizAuthModal.tsx#L128) | `Acceso inclusivo rural y orquestación multimoneda` | palabra técnica | `Entra con tu teléfono o tu carnet` |
| [L178](https://github.com/Open-Hub-Tec/yucu-protocol/blob/main/src/components/RaizAuthModal.tsx#L178) | `Billetera Stellar` | palabra técnica | `Tu cuenta` |
| [L183](https://github.com/Open-Hub-Tec/yucu-protocol/blob/main/src/components/RaizAuthModal.tsx#L183) | `Copiar clave pública Stellar abstraída` | palabra técnica | `Copiar el número de tu cuenta` |
| [L198](https://github.com/Open-Hub-Tec/yucu-protocol/blob/main/src/components/RaizAuthModal.tsx#L198) | `1. Selecciona tu Rol en el Ecosistema` | palabra técnica | `1. ¿Quién eres?` |
| [L212](https://github.com/Open-Hub-Tec/yucu-protocol/blob/main/src/components/RaizAuthModal.tsx#L212) | `Mixteca · Yungas · Minas` | acción poco clara | `De la Mixteca` |
| [L226](https://github.com/Open-Hub-Tec/yucu-protocol/blob/main/src/components/RaizAuthModal.tsx#L226) | `Open Hub Tlaxiaco` | inglés | `TecNM Tlaxiaco` |
| [L240](https://github.com/Open-Hub-Tec/yucu-protocol/blob/main/src/components/RaizAuthModal.tsx#L240) | `Tostadores & Galerías` | inglés | `Compra café y artesanía` |
| [L250](https://github.com/Open-Hub-Tec/yucu-protocol/blob/main/src/components/RaizAuthModal.tsx#L250) | `Métodos de acceso rural sin contraseñas:` | larga | `Elige cómo entrar:` |
| [L262](https://github.com/Open-Hub-Tec/yucu-protocol/blob/main/src/components/RaizAuthModal.tsx#L262) | `💬 SMS Móvil` | palabra técnica | `💬 Con un mensaje` |
| [L273](https://github.com/Open-Hub-Tec/yucu-protocol/blob/main/src/components/RaizAuthModal.tsx#L273) | `🪪 Carnet QR` | palabra técnica | `🪪 Con tu carnet` |
| [L284](https://github.com/Open-Hub-Tec/yucu-protocol/blob/main/src/components/RaizAuthModal.tsx#L284) | `👆 Huella` | acción poco clara | `👆 Con tu dedo` |
| [L336](https://github.com/Open-Hub-Tec/yucu-protocol/blob/main/src/components/RaizAuthModal.tsx#L336) | `Enviar Código SMS` | palabra técnica | `Enviar el mensaje` |
| [L342](https://github.com/Open-Hub-Tec/yucu-protocol/blob/main/src/components/RaizAuthModal.tsx#L342) | `Código enviado al celular (Demostración: 7421)` | larga | `Ya mandamos el código: 7421` |
| [L349](https://github.com/Open-Hub-Tec/yucu-protocol/blob/main/src/components/RaizAuthModal.tsx#L349) | `Autocompletar` | palabra técnica | `Poner el código` |
| [L359](https://github.com/Open-Hub-Tec/yucu-protocol/blob/main/src/components/RaizAuthModal.tsx#L359) | `Escribe 7421` | acción poco clara | `Escribe el código` |
| [L47](https://github.com/Open-Hub-Tec/yucu-protocol/blob/main/src/components/RaizAuthModal.tsx#L47) | `Por favor ingresa un número de teléfono válido` | larga | `Escribe tu número de teléfono` |
| [L57](https://github.com/Open-Hub-Tec/yucu-protocol/blob/main/src/components/RaizAuthModal.tsx#L57) | `Código de verificación inválido. Usa el código de prueba: 7421` | larga | `El código no es el correcto. Usa 7421.` |
| [L395](https://github.com/Open-Hub-Tec/yucu-protocol/blob/main/src/components/RaizAuthModal.tsx#L395) | `Escaneo de Credencial Comunitaria Física` | palabra técnica | `Leer tu carnet` |
| [L398](https://github.com/Open-Hub-Tec/yucu-protocol/blob/main/src/components/RaizAuthModal.tsx#L398) | `Para abuelos o artesanos sin teléfono inteligente propio. Los estudiantes del TecNM escanean el carnet impreso para activar su cuenta.` | larga | `¿No tienes celular? Un estudiante lee tu carnet por ti.` |
| [L430](https://github.com/Open-Hub-Tec/yucu-protocol/blob/main/src/components/RaizAuthModal.tsx#L430) | `Ingreso Seguro con Sensor de Huella` | afirmación sin pruebas | `Entrar con tu huella` |
| [L433](https://github.com/Open-Hub-Tec/yucu-protocol/blob/main/src/components/RaizAuthModal.tsx#L433) | `Tu huella digital firma criptográficamente tus cosechas en Stellar sin necesidad de recordar ninguna clave.` | palabra técnica | `Tu huella firma por ti. No necesitas recordar claves.` |
| [L443](https://github.com/Open-Hub-Tec/yucu-protocol/blob/main/src/components/RaizAuthModal.tsx#L443) | `Tocar Sensor de Huella` | palabra técnica | `Pon tu dedo aquí` |
| [L457](https://github.com/Open-Hub-Tec/yucu-protocol/blob/main/src/components/RaizAuthModal.tsx#L457) | `Acreditación Institucional TecNM · Campus Tlaxiaco` | afirmación sin pruebas | `Cuenta de estudiante del TecNM` |
| [L460](https://github.com/Open-Hub-Tec/yucu-protocol/blob/main/src/components/RaizAuthModal.tsx#L460) | `Nodo Open Hub: Estudiantes de ingeniería con fe pública comunitaria y residencias profesionales.` | palabra técnica | `Estudiantes del TecNM te ayudan a llenar tus datos.` |
| [L466](https://github.com/Open-Hub-Tec/yucu-protocol/blob/main/src/components/RaizAuthModal.tsx#L466) | `Número de Control / Matrícula TecNM:` | palabra técnica | `Tu número de estudiante:` |
| [L485](https://github.com/Open-Hub-Tec/yucu-protocol/blob/main/src/components/RaizAuthModal.tsx#L485) | `Ingresar como Estudiante Promotor TecNM` | larga | `Entrar como estudiante` |
| [L497](https://github.com/Open-Hub-Tec/yucu-protocol/blob/main/src/components/RaizAuthModal.tsx#L497) | `Acceso para Tostadurías, Cafeterías y Galerías` | larga | `Entrar como comprador` |
| [L500](https://github.com/Open-Hub-Tec/yucu-protocol/blob/main/src/components/RaizAuthModal.tsx#L500) | `Compra directa a precio justo con trazabilidad inmutable y facturación en su moneda local.` | palabra técnica | `Compra sin intermediarios y paga en pesos.` |
| [L506](https://github.com/Open-Hub-Tec/yucu-protocol/blob/main/src/components/RaizAuthModal.tsx#L506) | `Correo electrónico empresarial:` | palabra técnica | `Tu correo:` |
| [L525](https://github.com/Open-Hub-Tec/yucu-protocol/blob/main/src/components/RaizAuthModal.tsx#L525) | `Ingresar como Comprador Directo` | acción poco clara | `Entrar como comprador` |
| [L533](https://github.com/Open-Hub-Tec/yucu-protocol/blob/main/src/components/RaizAuthModal.tsx#L533) | `⚡ Perfiles Rápidos de Prueba (Para Demostración Trilateral)` | palabra técnica | `⚡ Cuentas de prueba` |
| [L570](https://github.com/Open-Hub-Tec/yucu-protocol/blob/main/src/components/RaizAuthModal.tsx#L570) | `Cuenta Stellar Protegida con Encriptación Local` | afirmación sin pruebas | `Tu cuenta se guarda en este teléfono` |

## Textos que prometen de más

- `Ingreso Seguro con Sensor de Huella` (L430): la ventana dice «seguro» sin explicar qué protege ni cómo se comprueba.
- `Acreditación Institucional TecNM · Campus Tlaxiaco` (L457) y `Estudiantes de ingeniería con fe pública comunitaria` (L460): afirman una acreditación y una «fe pública» que este prototipo no puede demostrar.
- `Compra directa a precio justo con trazabilidad inmutable` (L500): «precio justo» e «inmutable» son promesas que la pantalla no respalda.
- `Cuenta Stellar Protegida con Encriptación Local` (L570): no se explica ni se comprueba la protección.
- `Sin Contraseñas` (L125): se presenta como ventaja de seguridad sin explicar cómo se entra entonces.

## Fuentes

- [`AGENTS.md`](https://github.com/Open-Hub-Tec/yucu-protocol/blob/main/AGENTS.md), regla 8 y sección «Estilo».
- [`docs/arquitectura/FRONTEND.md`](https://github.com/Open-Hub-Tec/yucu-protocol/blob/main/docs/arquitectura/FRONTEND.md), secciones sobre chat, letra grande y textos claros.
- [`skills/student-offline-pwa/SKILL.md`](https://github.com/Open-Hub-Tec/yucu-protocol/blob/main/skills/student-offline-pwa/SKILL.md).
- [`src/components/RaizAuthModal.tsx`](https://github.com/Open-Hub-Tec/yucu-protocol/blob/main/src/components/RaizAuthModal.tsx), en `main`.
- [Issue #108](https://github.com/Open-Hub-Tec/yucu-protocol/issues/108), textos honestos.
