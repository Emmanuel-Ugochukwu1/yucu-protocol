#![no_std]
//! Pasaporte digital de lote.
//!
//! Datos mínimos (ADR-004, D5): en la cadena solo va lo que no identifica a una persona.
//! - El productor es su dirección (`Address`), nunca su nombre. El nombre vive fuera de la cadena,
//!   con consentimiento.
//! - `location` es la clave geoestadística de un municipio del INEGI, de una lista cerrada en el
//!   contrato; nunca la comunidad exacta ni un domicilio.
//! - `category`, `variety` y `volume_range` son códigos de listas cerradas definidas abajo. Un valor
//!   fuera de la lista se rechaza, así ningún campo de texto libre puede guardar un nombre.
//! - Ningún campo guarda montos.
//!
//! `code` (el folio) tiene formato fijo `PREFIJO-NÚMERO`: de 2 a 6 letras mayúsculas, un guion y de
//! 1 a 6 cifras. Cualquier otra cosa se rechaza.
//!
//! Un lote nace SIN certificar. Solo el nodo certificador lo certifica con `certify_lot`, anclando el
//! hash del dictamen de laboratorio o inspección. El `admin` puede revocar esa certificación y
//! actualizar el código del contrato (`upgrade`); ver README.md.
use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, symbol_short, Address, BytesN, Env,
    String, Symbol,
};

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    Unauthorized = 1,
    LotNotFound = 2,
    LotAlreadyExists = 3,
    AlreadyCertified = 4,
    NotCertified = 5,
    InvalidCode = 6,
    InvalidLocation = 7,
    InvalidCategory = 8,
    InvalidVariety = 9,
    InvalidVolumeRange = 10,
}

// ─────────────────────────── Listas cerradas ───────────────────────────
// `location` usa las claves geoestadísticas oficiales del INEGI: 5 cifras, 2 de la entidad
// federativa y 3 del municipio (Oaxaca es 20). No hay una numeración propia de Yucu que mantener
// aparte. Fuente: Catálogo Único de Claves Geoestadísticas del INEGI
// (https://www.inegi.org.mx/servicios/catalogounico.html). Nombres y claves: README.md.

/// Municipios permitidos en `location`, con su clave del INEGI.
pub const LOCATION_CHALCATONGO: u32 = 20_026; // Chalcatongo de Hidalgo
pub const LOCATION_SAN_JUAN_NUMI: u32 = 20_210; // San Juan Ñumí
pub const LOCATION_SAN_MIGUEL_EL_GRANDE: u32 = 20_269; // San Miguel el Grande
pub const LOCATION_TLAXIACO: u32 = 20_397; // Heroica Ciudad de Tlaxiaco
pub const LOCATION_YOSONDUA: u32 = 20_500; // Santiago Yosondúa

/// Categorías permitidas: 1 café, 2 miel, 3 maíz, 4 jitomate, 5 sombrero de palma,
/// 6 textil, 7 pulque, 8 barro.
pub const CATEGORY_COFFEE: u32 = 1;
pub const CATEGORY_HONEY: u32 = 2;
pub const CATEGORY_CORN: u32 = 3;
pub const CATEGORY_TOMATO: u32 = 4;
pub const CATEGORY_PALM_HAT: u32 = 5;
pub const CATEGORY_TEXTILE: u32 = 6;
pub const CATEGORY_PULQUE: u32 = 7;
pub const CATEGORY_CLAY: u32 = 8;

/// Variedades permitidas: 0 sin especificar (queda vacía, no se inventa), 1 multifloral,
/// 2 criollo, 3 telar de cintura, 4 bordado, 5 tejido de palma, 6 barro vidriado, 7 agave.
pub const VARIETY_UNSPECIFIED: u32 = 0;
pub const VARIETY_MULTIFLORAL: u32 = 1;
pub const VARIETY_CRIOLLO: u32 = 2;
pub const VARIETY_BACKSTRAP_LOOM: u32 = 3;
pub const VARIETY_EMBROIDERY: u32 = 4;
pub const VARIETY_PALM_WEAVE: u32 = 5;
pub const VARIETY_GLAZED_CLAY: u32 = 6;
pub const VARIETY_AGAVE: u32 = 7;

/// Rangos de volumen, en un solo lugar: 1 menos de 10 kg o piezas, 2 de 10 a 50,
/// 3 de 50 a 100, 4 más de 100. No se guardan kilos exactos.
pub const VOLUME_UNDER_10: u32 = 1;
pub const VOLUME_10_TO_50: u32 = 2;
pub const VOLUME_50_TO_100: u32 = 3;
pub const VOLUME_OVER_100: u32 = 4;

fn is_valid_location(code: u32) -> bool {
    matches!(
        code,
        LOCATION_TLAXIACO
            | LOCATION_SAN_JUAN_NUMI
            | LOCATION_SAN_MIGUEL_EL_GRANDE
            | LOCATION_CHALCATONGO
            | LOCATION_YOSONDUA
    )
}

fn is_valid_category(code: u32) -> bool {
    matches!(
        code,
        CATEGORY_COFFEE
            | CATEGORY_HONEY
            | CATEGORY_CORN
            | CATEGORY_TOMATO
            | CATEGORY_PALM_HAT
            | CATEGORY_TEXTILE
            | CATEGORY_PULQUE
            | CATEGORY_CLAY
    )
}

fn is_valid_variety(code: u32) -> bool {
    matches!(
        code,
        VARIETY_UNSPECIFIED
            | VARIETY_MULTIFLORAL
            | VARIETY_CRIOLLO
            | VARIETY_BACKSTRAP_LOOM
            | VARIETY_EMBROIDERY
            | VARIETY_PALM_WEAVE
            | VARIETY_GLAZED_CLAY
            | VARIETY_AGAVE
    )
}

fn is_valid_volume_range(code: u32) -> bool {
    matches!(
        code,
        VOLUME_UNDER_10 | VOLUME_10_TO_50 | VOLUME_50_TO_100 | VOLUME_OVER_100
    )
}

/// Folio `PREFIJO-NÚMERO`: prefijo de 2 a 6 letras A-Z, guion y de 1 a 6 cifras.
fn is_valid_code(code: &String) -> bool {
    const MAX_LEN: usize = 13; // 6 letras + guion + 6 cifras
    let len = code.len() as usize;
    if !(4..=MAX_LEN).contains(&len) {
        return false;
    }
    let mut bytes = [0u8; MAX_LEN];
    code.copy_into_slice(&mut bytes[..len]);

    let Some(dash) = bytes[..len].iter().position(|b| *b == b'-') else {
        return false;
    };
    let prefix = &bytes[..dash];
    let number = &bytes[dash + 1..len];
    (2..=6).contains(&prefix.len())
        && prefix.iter().all(|b| b.is_ascii_uppercase())
        && (1..=6).contains(&number.len())
        && number.iter().all(|b| b.is_ascii_digit())
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LotPassport {
    pub code: String,
    pub producer: Address,
    pub location: u32, // municipio de la lista cerrada, nunca la comunidad exacta
    pub category: u32, // código de la lista cerrada de categorías
    pub variety: u32,  // código de la lista cerrada de variedades
    pub volume_range: u32, // código de rango de volumen, nunca kilos exactos
    pub photo_hash: BytesN<32>, // SHA-256 de la foto (la foto vive fuera de la cadena)
    pub lab_cert_hash: Option<BytesN<32>>, // SHA-256 del dictamen; None hasta certificar
    pub certification_score: u32,
    pub registered_at: u64,
    pub certified: bool,
    pub certified_at: u64,
}

#[contracttype]
pub enum DataKey {
    Admin,
    Certifier,
    Lot(String),
}

const LOT_TAG: Symbol = symbol_short!("LOT_REG");
const CERT_TAG: Symbol = symbol_short!("LOT_CERT");
const REVOKE_TAG: Symbol = symbol_short!("LOT_REVOK");
const CERTIFIER_TAG: Symbol = symbol_short!("CERTIFIER");
const TTL_THRESHOLD: u32 = 100_000;
const TTL_EXTEND_TO: u32 = 500_000;

fn admin(env: &Env) -> Result<Address, Error> {
    env.storage()
        .instance()
        .get(&DataKey::Admin)
        .ok_or(Error::Unauthorized)
}

fn certifier(env: &Env) -> Result<Address, Error> {
    env.storage()
        .instance()
        .get(&DataKey::Certifier)
        .ok_or(Error::Unauthorized)
}

fn save(env: &Env, key: &DataKey, lot: &LotPassport) {
    env.storage().persistent().set(key, lot);
    env.storage()
        .persistent()
        .extend_ttl(key, TTL_THRESHOLD, TTL_EXTEND_TO);
    env.storage()
        .instance()
        .extend_ttl(TTL_THRESHOLD, TTL_EXTEND_TO);
}

#[contract]
pub struct LotPassportContract;

#[contractimpl]
impl LotPassportContract {
    /// El despliegue y la inicialización son un solo paso: no queda ningún momento en que
    /// alguien más pueda llamar a `initialize` primero.
    pub fn __constructor(env: Env, admin: Address, certifier: Address) {
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage()
            .instance()
            .set(&DataKey::Certifier, &certifier);
        env.storage()
            .instance()
            .extend_ttl(TTL_THRESHOLD, TTL_EXTEND_TO);
    }

    /// Cambia el nodo certificador (p. ej. si su llave se filtró). Solo el admin.
    pub fn set_certifier(env: Env, caller: Address, new_certifier: Address) -> Result<(), Error> {
        caller.require_auth();
        if caller != admin(&env)? {
            return Err(Error::Unauthorized);
        }
        env.storage()
            .instance()
            .set(&DataKey::Certifier, &new_certifier);
        env.storage()
            .instance()
            .extend_ttl(TTL_THRESHOLD, TTL_EXTEND_TO);
        env.events().publish((CERTIFIER_TAG,), new_certifier);
        Ok(())
    }

    /// Dirección del nodo certificador actual.
    pub fn get_certifier(env: Env) -> Result<Address, Error> {
        certifier(&env)
    }

    /// Registra un lote. Firman el nodo certificador y el propio productor: la firma del productor
    /// es su consentimiento y la prueba de su autoría.
    #[allow(clippy::too_many_arguments)]
    pub fn register_lot(
        env: Env,
        caller: Address,
        code: String,
        producer: Address,
        location: u32,
        category: u32,
        variety: u32,
        volume_range: u32,
        photo_hash: BytesN<32>,
    ) -> Result<(), Error> {
        caller.require_auth();
        if caller != certifier(&env)? {
            return Err(Error::Unauthorized);
        }
        producer.require_auth();

        if !is_valid_code(&code) {
            return Err(Error::InvalidCode);
        }
        if !is_valid_location(location) {
            return Err(Error::InvalidLocation);
        }
        if !is_valid_category(category) {
            return Err(Error::InvalidCategory);
        }
        if !is_valid_variety(variety) {
            return Err(Error::InvalidVariety);
        }
        if !is_valid_volume_range(volume_range) {
            return Err(Error::InvalidVolumeRange);
        }

        let key = DataKey::Lot(code.clone());
        if env.storage().persistent().has(&key) {
            return Err(Error::LotAlreadyExists);
        }

        let timestamp = env.ledger().timestamp();
        let passport = LotPassport {
            code: code.clone(),
            producer,
            location,
            category,
            variety,
            volume_range,
            photo_hash,
            lab_cert_hash: None,
            certification_score: 0,
            registered_at: timestamp,
            certified: false,
            certified_at: 0,
        };
        save(&env, &key, &passport);

        env.events().publish((LOT_TAG, code), timestamp);
        Ok(())
    }

    /// Certifica un lote con el hash del dictamen. Solo el nodo certificador.
    pub fn certify_lot(
        env: Env,
        caller: Address,
        code: String,
        lab_cert_hash: BytesN<32>,
        certification_score: u32,
    ) -> Result<(), Error> {
        caller.require_auth();
        if caller != certifier(&env)? {
            return Err(Error::Unauthorized);
        }

        let key = DataKey::Lot(code.clone());
        let mut lot: LotPassport = env
            .storage()
            .persistent()
            .get(&key)
            .ok_or(Error::LotNotFound)?;
        if lot.certified {
            return Err(Error::AlreadyCertified);
        }

        lot.lab_cert_hash = Some(lab_cert_hash);
        lot.certification_score = certification_score;
        lot.certified = true;
        lot.certified_at = env.ledger().timestamp();
        save(&env, &key, &lot);

        env.events().publish((CERT_TAG, code), certification_score);
        Ok(())
    }

    /// Deja un lote sin certificar. Sirve si se filtra la llave del certificador o si el dictamen
    /// se anula. Pueden llamarla el certificador o el admin.
    pub fn revoke_certification(env: Env, caller: Address, code: String) -> Result<(), Error> {
        caller.require_auth();
        if caller != admin(&env)? && caller != certifier(&env)? {
            return Err(Error::Unauthorized);
        }

        let key = DataKey::Lot(code.clone());
        let mut lot: LotPassport = env
            .storage()
            .persistent()
            .get(&key)
            .ok_or(Error::LotNotFound)?;
        if !lot.certified {
            return Err(Error::NotCertified);
        }

        lot.lab_cert_hash = None;
        lot.certification_score = 0;
        lot.certified = false;
        lot.certified_at = 0;
        save(&env, &key, &lot);

        env.events()
            .publish((REVOKE_TAG, code), env.ledger().timestamp());
        Ok(())
    }

    /// Alarga la vida de un lote para que su QR siga verificándose. No cambia ningún dato, así que
    /// cualquiera puede pagar la extensión (por ejemplo, el servidor o un estudiante).
    pub fn extend_lot_ttl(env: Env, code: String) -> Result<(), Error> {
        let key = DataKey::Lot(code);
        if !env.storage().persistent().has(&key) {
            return Err(Error::LotNotFound);
        }
        env.storage()
            .persistent()
            .extend_ttl(&key, TTL_THRESHOLD, TTL_EXTEND_TO);
        env.storage()
            .instance()
            .extend_ttl(TTL_THRESHOLD, TTL_EXTEND_TO);
        Ok(())
    }

    /// Cambia el código del contrato. Solo el admin: en testnet basta una cuenta; antes de mainnet
    /// debe ser una cuenta multifirma (ver README.md).
    pub fn upgrade(env: Env, caller: Address, new_wasm_hash: BytesN<32>) -> Result<(), Error> {
        caller.require_auth();
        if caller != admin(&env)? {
            return Err(Error::Unauthorized);
        }
        env.deployer().update_current_contract_wasm(new_wasm_hash);
        Ok(())
    }

    /// Consulta pública del pasaporte de un lote por su folio.
    pub fn get_lot(env: Env, code: String) -> Result<LotPassport, Error> {
        env.storage()
            .persistent()
            .get(&DataKey::Lot(code))
            .ok_or(Error::LotNotFound)
    }
}

#[cfg(test)]
mod test;
