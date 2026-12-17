#![no_std]
//! Regalías de reventa para piezas registradas con aval comunitario.
//!
//! Reglas de seguridad (auditoría técnica, oct 2026):
//! - El registro exige la firma de la artesana Y del sello comunitario (derechos colectivos).
//! - La reventa exige la firma del comprador Y del dueño actual (nadie compra sin que el dueño acepte).
//! - Solo se aceptan tokens de pago que el admin haya permitido: nadie "paga" con un token propio.
//! - Se rechazan precios cuya regalía se redondearía a 0.
//! - La regalía va a la artesana original o la reventa entera falla (`RecipientCannotReceive`).
//!   Nunca se manda a otra cuenta: ni al vendedor, ni al Tequio, ni al admin.
//! - El traspaso con consentimiento (`transfer_with_artisan_consent`) cambia de dueño sin mover
//!   tokens y sin Tequio; ver README.md.
//!
//! Límite: la regalía solo aplica a reventas que pasan por este contrato. Una reventa física fuera
//! de la cadena no se puede obligar desde aquí; para eso se necesita un contrato escrito con el
//! comprador.
use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, symbol_short, token, Address, BytesN, Env,
};

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum RoyaltyError {
    ItemAlreadyRegistered = 1,
    ItemNotFound = 2,
    Unauthorized = 3,
    InvalidResalePrice = 4,
    TokenNotAllowed = 5,
    RecipientCannotReceive = 6,
    InsufficientFunds = 7,
    NotInitialized = 8,
    /// El precio es tan grande que la regalía o el Tequio no caben en `i128`.
    AmountTooLarge = 9,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CulturalHeritageItem {
    pub item_id: BytesN<32>,
    pub original_artisan: Address,
    pub current_owner: Address,
    pub community_seal: Address,
    pub provenance_attestation_uid: BytesN<32>,
    pub created_at: u64,
}

#[contracttype]
pub enum DataKey {
    Admin,
    CommunalTequioTreasury,
    Item(BytesN<32>),
    AllowedToken(Address),
}

/// Porcentajes oficiales del protocolo (ver `src/config/protocolFees.ts`).
pub const ARTISAN_ROYALTY_BPS: i128 = 1_000; // 10.00 % regalía a la artesana original
pub const TEQUIO_COMMUNAL_BPS: i128 = 200; // 2.00 % fondo comunitario (Tequio)
const TOTAL_BPS: i128 = 10_000;
const TTL_THRESHOLD: u32 = 100_000;
const TTL_EXTEND_TO: u32 = 500_000;

/// Parte de `amount` en puntos base (`amount * bps / 10 000`).
///
/// Usa aritmética comprobada: si `amount * bps` no cabe en `i128`, devuelve `AmountTooLarge` en vez
/// de un monto equivocado (en Rust, multiplicar con `*` y desbordar entra en pánico en debug y da
/// la vuelta en release). La división trunca hacia cero, igual que antes, así que el redondeo no
/// cambia; quien llama rechaza los precios donde la parte quedaría en 0.
fn bps_of(amount: i128, bps: i128) -> Result<i128, RoyaltyError> {
    amount
        .checked_mul(bps)
        .and_then(|scaled| scaled.checked_div(TOTAL_BPS))
        .ok_or(RoyaltyError::AmountTooLarge)
}

fn save_item(env: &Env, key: &DataKey, item: &CulturalHeritageItem) {
    env.storage().persistent().set(key, item);
    env.storage()
        .persistent()
        .extend_ttl(key, TTL_THRESHOLD, TTL_EXTEND_TO);
    env.storage()
        .instance()
        .extend_ttl(TTL_THRESHOLD, TTL_EXTEND_TO);
}

#[contract]
pub struct PerpetualRoyaltiesContract;

#[contractimpl]
impl PerpetualRoyaltiesContract {
    /// El despliegue y la inicialización son un solo paso: no queda ningún momento en que
    /// alguien más pueda llamar a `initialize` primero.
    pub fn __constructor(env: Env, admin: Address, communal_treasury: Address) {
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage()
            .instance()
            .set(&DataKey::CommunalTequioTreasury, &communal_treasury);
        env.storage()
            .instance()
            .extend_ttl(TTL_THRESHOLD, TTL_EXTEND_TO);
    }

    /// Permite o bloquea un token de pago para las reventas. Solo el admin (en testnet, el USDC de
    /// prueba). Con un token fuera de la lista, `execute_secondary_sale` falla con `TokenNotAllowed`.
    pub fn set_allowed_token(
        env: Env,
        caller: Address,
        payment_token: Address,
        allowed: bool,
    ) -> Result<(), RoyaltyError> {
        caller.require_auth();
        let admin: Address = env
            .storage()
            .instance()
            .get(&DataKey::Admin)
            .ok_or(RoyaltyError::NotInitialized)?;
        if caller != admin {
            return Err(RoyaltyError::Unauthorized);
        }

        let key = DataKey::AllowedToken(payment_token.clone());
        if allowed {
            env.storage().persistent().set(&key, &true);
            env.storage()
                .persistent()
                .extend_ttl(&key, TTL_THRESHOLD, TTL_EXTEND_TO);
        } else {
            env.storage().persistent().remove(&key);
        }
        env.events().publish(
            (symbol_short!("token"), symbol_short!("allowed")),
            (payment_token, allowed),
        );
        Ok(())
    }

    /// Registra una pieza. Firman la artesana y el sello de la comunidad. La pieza se identifica por
    /// `item_id` y por `provenance_attestation_uid`; su descripción vive fuera de la cadena.
    pub fn register_heritage_item(
        env: Env,
        item_id: BytesN<32>,
        artisan: Address,
        community_seal: Address,
        provenance_attestation_uid: BytesN<32>,
    ) -> Result<(), RoyaltyError> {
        artisan.require_auth();
        // Si el sello comunitario es la misma cuenta de la artesana, una firma cubre los dos papeles.
        if community_seal != artisan {
            community_seal.require_auth();
        }

        let item_key = DataKey::Item(item_id.clone());
        if env.storage().persistent().has(&item_key) {
            return Err(RoyaltyError::ItemAlreadyRegistered);
        }

        let item = CulturalHeritageItem {
            item_id: item_id.clone(),
            original_artisan: artisan.clone(),
            current_owner: artisan,
            community_seal,
            provenance_attestation_uid,
            created_at: env.ledger().timestamp(),
        };
        save_item(&env, &item_key, &item);

        env.events()
            .publish((symbol_short!("artisan"), symbol_short!("reg")), item_id);
        Ok(())
    }

    /// Reventa con 10 % de regalía y 2 % al Tequio. Firman comprador y dueño actual.
    pub fn execute_secondary_sale(
        env: Env,
        item_id: BytesN<32>,
        buyer: Address,
        payment_token: Address,
        sale_price: i128,
    ) -> Result<(), RoyaltyError> {
        let item_key = DataKey::Item(item_id.clone());
        let mut item: CulturalHeritageItem = env
            .storage()
            .persistent()
            .get(&item_key)
            .ok_or(RoyaltyError::ItemNotFound)?;

        // Una autoventa no vale y se rechaza antes de pedir firmas: Soroban no acepta dos
        // `require_auth` sobre la misma dirección en la misma llamada, y aquí no hace falta ninguna.
        if buyer == item.current_owner {
            return Err(RoyaltyError::Unauthorized);
        }

        // Firman el comprador y el dueño actual (que acepta la venta y el precio).
        buyer.require_auth();
        item.current_owner.require_auth();

        let allowed_key = DataKey::AllowedToken(payment_token.clone());
        if !env.storage().persistent().has(&allowed_key) {
            return Err(RoyaltyError::TokenNotAllowed);
        }
        env.storage()
            .persistent()
            .extend_ttl(&allowed_key, TTL_THRESHOLD, TTL_EXTEND_TO);

        if sale_price <= 0 {
            return Err(RoyaltyError::InvalidResalePrice);
        }

        let artisan_royalty = bps_of(sale_price, ARTISAN_ROYALTY_BPS)?;
        let tequio_amount = bps_of(sale_price, TEQUIO_COMMUNAL_BPS)?;
        // Un precio demasiado bajo redondearía la regalía o el Tequio a 0: no se acepta, porque la
        // artesana cobraría 0 sin que nadie lo note.
        if artisan_royalty <= 0 || tequio_amount <= 0 {
            return Err(RoyaltyError::InvalidResalePrice);
        }
        let seller_proceeds = sale_price
            .checked_sub(artisan_royalty)
            .and_then(|rest| rest.checked_sub(tequio_amount))
            .ok_or(RoyaltyError::AmountTooLarge)?;

        let communal_treasury: Address = env
            .storage()
            .instance()
            .get(&DataKey::CommunalTequioTreasury)
            .ok_or(RoyaltyError::NotInitialized)?;

        let token_client = token::Client::new(&env, &payment_token);
        if token_client.balance(&buyer) < sale_price {
            return Err(RoyaltyError::InsufficientFunds);
        }

        // Si un cobro falla, se devuelve `Err` y la invocación termina en error. Soroban aplica la
        // transacción completa o nada: al fallar, se deshacen los `transfer` que ya se ejecutaron
        // (por ejemplo, el de la regalía a la artesana) y el cambio de dueño. Por eso no hace falta
        // "compensar" a mano ni queda dinero a medias: la regalía nunca se desvía a otra cuenta. Lo
        // comprueba `la_reventa_falla_si_la_comunidad_no_puede_recibir`: ningún saldo cambia cuando
        // el segundo cobro falla.
        let seller = item.current_owner.clone();
        if token_client
            .try_transfer(&buyer, &item.original_artisan, &artisan_royalty)
            .is_err()
        {
            return Err(RoyaltyError::RecipientCannotReceive);
        }
        if token_client
            .try_transfer(&buyer, &communal_treasury, &tequio_amount)
            .is_err()
        {
            return Err(RoyaltyError::RecipientCannotReceive);
        }
        if token_client
            .try_transfer(&buyer, &seller, &seller_proceeds)
            .is_err()
        {
            return Err(RoyaltyError::RecipientCannotReceive);
        }

        item.current_owner = buyer.clone();
        save_item(&env, &item_key, &item);

        env.events().publish(
            (symbol_short!("resale"), symbol_short!("complete")),
            (item_id, seller, buyer, artisan_royalty),
        );
        Ok(())
    }

    /// Traspasa la pieza sin mover tokens: firman el dueño actual, el nuevo dueño y la artesana
    /// original. Sirve cuando la regalía se pagó en efectivo o cuando la artesana acepta un cambio
    /// de manos sin regalía (trueque o regalo). No lleva Tequio.
    ///
    /// Si la artesana es también la dueña actual, su firma cubre los dos papeles (dueña y artesana):
    /// el contrato le pide autorización una sola vez.
    pub fn transfer_with_artisan_consent(
        env: Env,
        item_id: BytesN<32>,
        new_owner: Address,
        receipt_hash: Option<BytesN<32>>,
    ) -> Result<(), RoyaltyError> {
        let item_key = DataKey::Item(item_id.clone());
        let mut item: CulturalHeritageItem = env
            .storage()
            .persistent()
            .get(&item_key)
            .ok_or(RoyaltyError::ItemNotFound)?;

        if new_owner == item.current_owner {
            return Err(RoyaltyError::Unauthorized);
        }

        // Una firma por dirección: Soroban rechaza dos `require_auth` sobre la misma cuenta en la
        // misma llamada. Pasa cuando la artesana es también la dueña actual (regalo o trueque) o
        // cuando la pieza vuelve a sus manos: una sola firma cubre los dos papeles.
        item.current_owner.require_auth();
        if new_owner != item.original_artisan {
            new_owner.require_auth();
        }
        if item.original_artisan != item.current_owner {
            item.original_artisan.require_auth();
        }

        let previous_owner = item.current_owner.clone();
        item.current_owner = new_owner.clone();
        save_item(&env, &item_key, &item);

        env.events().publish(
            (symbol_short!("consent"), symbol_short!("transfer")),
            (item_id, previous_owner, new_owner, receipt_hash),
        );
        Ok(())
    }

    /// Cambia el código del contrato. Solo el admin: en testnet basta una cuenta; antes de mainnet
    /// debe ser una cuenta multifirma (ver README.md).
    pub fn upgrade(
        env: Env,
        caller: Address,
        new_wasm_hash: BytesN<32>,
    ) -> Result<(), RoyaltyError> {
        caller.require_auth();
        let admin: Address = env
            .storage()
            .instance()
            .get(&DataKey::Admin)
            .ok_or(RoyaltyError::NotInitialized)?;
        if caller != admin {
            return Err(RoyaltyError::Unauthorized);
        }
        env.deployer().update_current_contract_wasm(new_wasm_hash);
        Ok(())
    }

    /// Consulta los datos de una pieza.
    pub fn get_item(env: Env, item_id: BytesN<32>) -> Result<CulturalHeritageItem, RoyaltyError> {
        env.storage()
            .persistent()
            .get(&DataKey::Item(item_id))
            .ok_or(RoyaltyError::ItemNotFound)
    }
}

#[cfg(test)]
mod test;
