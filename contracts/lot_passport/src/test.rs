#![cfg(test)]
use super::*;
use soroban_sdk::testutils::{Address as _, Ledger as _, MockAuth, MockAuthInvoke};
use soroban_sdk::{Env, IntoVal, String};

/// Devuelve (env, cliente, admin, certificador, productor).
fn setup<'a>() -> (
    Env,
    LotPassportContractClient<'a>,
    Address,
    Address,
    Address,
) {
    let env = Env::default();
    env.mock_all_auths();
    let admin = Address::generate(&env);
    let certifier = Address::generate(&env);
    let id = env.register(LotPassportContract, (admin.clone(), certifier.clone()));
    let client = LotPassportContractClient::new(&env, &id);
    let producer = Address::generate(&env);
    (env, client, admin, certifier, producer)
}

fn registrar(
    env: &Env,
    c: &LotPassportContractClient,
    certifier: &Address,
    producer: &Address,
    code: &str,
) {
    c.register_lot(
        certifier,
        &String::from_str(env, code),
        producer,
        &LOCATION_SAN_JUAN_NUMI,
        &CATEGORY_HONEY,
        &VARIETY_MULTIFLORAL,
        &VOLUME_10_TO_50,
        &BytesN::from_array(env, &[7u8; 32]),
    );
}

fn registrar_con(
    env: &Env,
    c: &LotPassportContractClient,
    certifier: &Address,
    producer: &Address,
    code: &str,
    location: u32,
    category: u32,
    variety: u32,
    volume_range: u32,
) {
    c.register_lot(
        certifier,
        &String::from_str(env, code),
        producer,
        &location,
        &category,
        &variety,
        &volume_range,
        &BytesN::from_array(env, &[7u8; 32]),
    );
}

#[test]
fn el_constructor_ata_el_admin_y_el_certificador() {
    let env = Env::default();
    env.mock_all_auths();
    let admin = Address::generate(&env);
    let certifier = Address::generate(&env);
    let id = env.register(LotPassportContract, (admin.clone(), certifier.clone()));
    let c = LotPassportContractClient::new(&env, &id);

    assert_eq!(c.get_certifier(), certifier);

    let intruso = Address::generate(&env);
    assert_eq!(
        c.try_set_certifier(&intruso, &intruso),
        Err(Ok(Error::Unauthorized))
    );
    assert_eq!(c.get_certifier(), certifier);
}

#[test]
fn el_lote_nace_sin_certificar_y_luego_se_certifica() {
    let (env, c, _admin, certifier, producer) = setup();
    registrar(&env, &c, &certifier, &producer, "MIEL-001");

    let lot = c.get_lot(&String::from_str(&env, "MIEL-001"));
    assert!(!lot.certified);
    assert_eq!(lot.lab_cert_hash, None);
    assert_eq!(lot.producer, producer);
    assert_eq!(lot.location, LOCATION_SAN_JUAN_NUMI);
    assert_eq!(lot.category, CATEGORY_HONEY);
    assert_eq!(lot.variety, VARIETY_MULTIFLORAL);
    assert_eq!(lot.volume_range, VOLUME_10_TO_50);

    c.certify_lot(
        &certifier,
        &String::from_str(&env, "MIEL-001"),
        &BytesN::from_array(&env, &[8u8; 32]),
        &87,
    );
    let lot = c.get_lot(&String::from_str(&env, "MIEL-001"));
    assert!(lot.certified);
    assert_eq!(lot.certification_score, 87);
}

#[test]
fn sin_la_firma_de_la_productora_no_se_registra() {
    let env = Env::default();
    let admin = Address::generate(&env);
    let certifier = Address::generate(&env);
    let id = env.register(LotPassportContract, (admin, certifier.clone()));
    let c = LotPassportContractClient::new(&env, &id);
    let producer = Address::generate(&env);
    let code = String::from_str(&env, "MIEL-001");
    let photo = BytesN::from_array(&env, &[7u8; 32]);

    // Autorización selectiva: solo firma el certificador, la productora no.
    env.mock_auths(&[MockAuth {
        address: &certifier,
        invoke: &MockAuthInvoke {
            contract: &id,
            fn_name: "register_lot",
            args: (
                certifier.clone(),
                code.clone(),
                producer.clone(),
                LOCATION_SAN_JUAN_NUMI,
                CATEGORY_HONEY,
                VARIETY_MULTIFLORAL,
                VOLUME_10_TO_50,
                photo.clone(),
            )
                .into_val(&env),
            sub_invokes: &[],
        },
    }]);

    let res = c.try_register_lot(
        &certifier,
        &code,
        &producer,
        &LOCATION_SAN_JUAN_NUMI,
        &CATEGORY_HONEY,
        &VARIETY_MULTIFLORAL,
        &VOLUME_10_TO_50,
        &photo,
    );
    assert!(res.is_err(), "sin la firma de la productora no hay lote");
    assert_eq!(c.try_get_lot(&code), Err(Ok(Error::LotNotFound)));
}

#[test]
fn solo_el_certificador_registra_y_certifica() {
    let (env, c, _admin, certifier, producer) = setup();
    let intruso = Address::generate(&env);
    let res = c.try_register_lot(
        &intruso,
        &String::from_str(&env, "X-1"),
        &producer,
        &LOCATION_TLAXIACO,
        &CATEGORY_TEXTILE,
        &VARIETY_BACKSTRAP_LOOM,
        &VOLUME_UNDER_10,
        &BytesN::from_array(&env, &[1u8; 32]),
    );
    assert_eq!(res, Err(Ok(Error::Unauthorized)));

    registrar(&env, &c, &certifier, &producer, "MIEL-002");
    let res = c.try_certify_lot(
        &intruso,
        &String::from_str(&env, "MIEL-002"),
        &BytesN::from_array(&env, &[8u8; 32]),
        &99,
    );
    assert_eq!(res, Err(Ok(Error::Unauthorized)));
}

#[test]
fn no_se_duplica_ni_se_recertifica() {
    let (env, c, _admin, certifier, producer) = setup();
    registrar(&env, &c, &certifier, &producer, "MIEL-003");
    let res = c.try_register_lot(
        &certifier,
        &String::from_str(&env, "MIEL-003"),
        &producer,
        &LOCATION_SAN_JUAN_NUMI,
        &CATEGORY_HONEY,
        &VARIETY_MULTIFLORAL,
        &VOLUME_UNDER_10,
        &BytesN::from_array(&env, &[1u8; 32]),
    );
    assert_eq!(res, Err(Ok(Error::LotAlreadyExists)));

    c.certify_lot(
        &certifier,
        &String::from_str(&env, "MIEL-003"),
        &BytesN::from_array(&env, &[8u8; 32]),
        &80,
    );
    let res = c.try_certify_lot(
        &certifier,
        &String::from_str(&env, "MIEL-003"),
        &BytesN::from_array(&env, &[9u8; 32]),
        &95,
    );
    assert_eq!(res, Err(Ok(Error::AlreadyCertified)));
}

#[test]
fn el_admin_no_registra_lotes() {
    let (env, c, admin, _certifier, producer) = setup();
    let res = c.try_register_lot(
        &admin,
        &String::from_str(&env, "MIEL-004"),
        &producer,
        &LOCATION_SAN_JUAN_NUMI,
        &CATEGORY_HONEY,
        &VARIETY_MULTIFLORAL,
        &VOLUME_UNDER_10,
        &BytesN::from_array(&env, &[1u8; 32]),
    );
    assert_eq!(res, Err(Ok(Error::Unauthorized)));
}

#[test]
fn el_admin_cambia_el_certificador_y_el_anterior_ya_no_registra() {
    let (env, c, admin, certifier, producer) = setup();
    let nuevo = Address::generate(&env);
    c.set_certifier(&admin, &nuevo);
    assert_eq!(c.get_certifier(), nuevo);

    registrar(&env, &c, &nuevo, &producer, "MIEL-005");
    let res = c.try_register_lot(
        &certifier,
        &String::from_str(&env, "MIEL-006"),
        &producer,
        &LOCATION_SAN_JUAN_NUMI,
        &CATEGORY_HONEY,
        &VARIETY_MULTIFLORAL,
        &VOLUME_UNDER_10,
        &BytesN::from_array(&env, &[1u8; 32]),
    );
    assert_eq!(res, Err(Ok(Error::Unauthorized)));
}

#[test]
fn certificar_o_consultar_un_lote_inexistente_devuelve_error() {
    let (env, c, _admin, certifier, _producer) = setup();
    let inexistente = String::from_str(&env, "LOTE-404");

    let res_cert = c.try_certify_lot(
        &certifier,
        &inexistente,
        &BytesN::from_array(&env, &[4u8; 32]),
        &90,
    );
    assert_eq!(res_cert, Err(Ok(Error::LotNotFound)));

    let res_get = c.try_get_lot(&inexistente);
    assert_eq!(res_get, Err(Ok(Error::LotNotFound)));
}

#[test]
fn el_folio_con_minusculas_espacios_o_largo_de_mas_se_rechaza() {
    let (env, c, _admin, certifier, producer) = setup();

    for code in [
        "miel-001",     // minúsculas
        "MIEL 001",     // espacio en vez de guion
        "MIEL-1234567", // 7 cifras
        "MIEL",         // sin guion ni número
        "M-001",        // prefijo de una letra
        "MIELELARGO-1", // prefijo de 10 letras
        "MIEL-00A",     // cifras mezcladas con letras
        "MIEL-001-2",   // dos guiones
    ] {
        let res = c.try_register_lot(
            &certifier,
            &String::from_str(&env, code),
            &producer,
            &LOCATION_TLAXIACO,
            &CATEGORY_HONEY,
            &VARIETY_MULTIFLORAL,
            &VOLUME_10_TO_50,
            &BytesN::from_array(&env, &[1u8; 32]),
        );
        assert_eq!(res, Err(Ok(Error::InvalidCode)), "folio aceptado: {code}");
    }

    registrar(&env, &c, &certifier, &producer, "MIEL-1");
    registrar(&env, &c, &certifier, &producer, "PALMA-123456");
    assert!(!c.get_lot(&String::from_str(&env, "PALMA-123456")).certified);
}

#[test]
fn las_claves_de_municipio_son_las_del_inegi() {
    // Claves del Catálogo Único de Claves Geoestadísticas del INEGI (Oaxaca es la entidad 20).
    // Si alguien cambia una constante, esta prueba falla: hay que volver a verificar la fuente.
    assert_eq!(LOCATION_CHALCATONGO, 20_026);
    assert_eq!(LOCATION_SAN_JUAN_NUMI, 20_210);
    assert_eq!(LOCATION_SAN_MIGUEL_EL_GRANDE, 20_269);
    assert_eq!(LOCATION_TLAXIACO, 20_397);
    assert_eq!(LOCATION_YOSONDUA, 20_500);
}

#[test]
fn el_municipio_fuera_de_la_lista_se_rechaza() {
    let (env, c, _admin, certifier, producer) = setup();
    for location in [
        0,      // sin municipio
        99,     // numeración vieja de Yucu, ya no vale
        20_001, // clave válida del INEGI (Abejones), pero fuera de la lista de Yucu
        20_398, // clave válida del INEGI (Ayoquezco de Aldama), también fuera de la lista
        20_999, // no existe: Oaxaca llega al municipio 570
        21_397, // Tlaxiaco con otra entidad federativa
    ] {
        let res = c.try_register_lot(
            &certifier,
            &String::from_str(&env, "MIEL-010"),
            &producer,
            &location,
            &CATEGORY_HONEY,
            &VARIETY_MULTIFLORAL,
            &VOLUME_10_TO_50,
            &BytesN::from_array(&env, &[1u8; 32]),
        );
        assert_eq!(
            res,
            Err(Ok(Error::InvalidLocation)),
            "clave aceptada: {location}"
        );
    }

    // La misma llamada con una clave de la lista sí se acepta.
    registrar(&env, &c, &certifier, &producer, "MIEL-010");
    assert_eq!(
        c.get_lot(&String::from_str(&env, "MIEL-010")).location,
        LOCATION_SAN_JUAN_NUMI
    );
}

#[test]
fn la_categoria_fuera_de_la_lista_se_rechaza_y_la_de_la_lista_se_acepta() {
    let (env, c, _admin, certifier, producer) = setup();
    let res = c.try_register_lot(
        &certifier,
        &String::from_str(&env, "MIEL-011"),
        &producer,
        &LOCATION_TLAXIACO,
        &99,
        &VARIETY_UNSPECIFIED,
        &VOLUME_10_TO_50,
        &BytesN::from_array(&env, &[1u8; 32]),
    );
    assert_eq!(res, Err(Ok(Error::InvalidCategory)));

    registrar_con(
        &env,
        &c,
        &certifier,
        &producer,
        "CAFE-011",
        LOCATION_TLAXIACO,
        CATEGORY_COFFEE,
        VARIETY_CRIOLLO,
        VOLUME_10_TO_50,
    );
    assert_eq!(
        c.get_lot(&String::from_str(&env, "CAFE-011")).category,
        CATEGORY_COFFEE
    );
}

#[test]
fn la_variedad_y_el_rango_de_volumen_fuera_de_la_lista_se_rechazan() {
    let (env, c, _admin, certifier, producer) = setup();
    let res = c.try_register_lot(
        &certifier,
        &String::from_str(&env, "MIEL-012"),
        &producer,
        &LOCATION_TLAXIACO,
        &CATEGORY_HONEY,
        &99,
        &VOLUME_10_TO_50,
        &BytesN::from_array(&env, &[1u8; 32]),
    );
    assert_eq!(res, Err(Ok(Error::InvalidVariety)));

    let res = c.try_register_lot(
        &certifier,
        &String::from_str(&env, "MIEL-013"),
        &producer,
        &LOCATION_TLAXIACO,
        &CATEGORY_HONEY,
        &VARIETY_MULTIFLORAL,
        &99,
        &BytesN::from_array(&env, &[1u8; 32]),
    );
    assert_eq!(res, Err(Ok(Error::InvalidVolumeRange)));
}

#[test]
fn extender_el_ttl_mantiene_el_lote_legible() {
    let (env, c, _admin, certifier, producer) = setup();
    registrar(&env, &c, &certifier, &producer, "MIEL-020");

    // Casi al final del TTL original (TTL_EXTEND_TO = 500_000 ledgers).
    env.ledger().with_mut(|l| l.sequence_number += 400_000);
    c.extend_lot_ttl(&String::from_str(&env, "MIEL-020"));

    // Más allá del TTL original: sin la extensión, el lote ya no se podría leer.
    env.ledger().with_mut(|l| l.sequence_number += 200_000);
    let lot = c.get_lot(&String::from_str(&env, "MIEL-020"));
    assert_eq!(lot.producer, producer);
}

#[test]
fn extender_el_ttl_de_un_lote_inexistente_devuelve_error() {
    let (env, c, _admin, _certifier, _producer) = setup();
    let res = c.try_extend_lot_ttl(&String::from_str(&env, "LOTE-404"));
    assert_eq!(res, Err(Ok(Error::LotNotFound)));
}

#[test]
fn revocar_deja_el_lote_sin_certificar_y_se_puede_certificar_de_nuevo() {
    let (env, c, admin, certifier, producer) = setup();
    registrar(&env, &c, &certifier, &producer, "MIEL-030");
    c.certify_lot(
        &certifier,
        &String::from_str(&env, "MIEL-030"),
        &BytesN::from_array(&env, &[8u8; 32]),
        &80,
    );

    c.revoke_certification(&admin, &String::from_str(&env, "MIEL-030"));
    let lot = c.get_lot(&String::from_str(&env, "MIEL-030"));
    assert!(!lot.certified);
    assert_eq!(lot.lab_cert_hash, None);
    assert_eq!(lot.certification_score, 0);

    let res = c.try_revoke_certification(&certifier, &String::from_str(&env, "MIEL-030"));
    assert_eq!(res, Err(Ok(Error::NotCertified)));

    c.certify_lot(
        &certifier,
        &String::from_str(&env, "MIEL-030"),
        &BytesN::from_array(&env, &[9u8; 32]),
        &91,
    );
    assert!(c.get_lot(&String::from_str(&env, "MIEL-030")).certified);
}

#[test]
fn una_cuenta_ajena_no_revoca() {
    let (env, c, _admin, certifier, producer) = setup();
    registrar(&env, &c, &certifier, &producer, "MIEL-031");
    c.certify_lot(
        &certifier,
        &String::from_str(&env, "MIEL-031"),
        &BytesN::from_array(&env, &[8u8; 32]),
        &80,
    );

    let intruso = Address::generate(&env);
    let res = c.try_revoke_certification(&intruso, &String::from_str(&env, "MIEL-031"));
    assert_eq!(res, Err(Ok(Error::Unauthorized)));
    assert!(c.get_lot(&String::from_str(&env, "MIEL-031")).certified);
}

#[test]
fn solo_el_admin_pasa_la_verificacion_de_upgrade() {
    let (env, c, admin, _certifier, _producer) = setup();
    let intruso = Address::generate(&env);
    let hash = BytesN::from_array(&env, &[3u8; 32]);

    assert_eq!(c.try_upgrade(&intruso, &hash), Err(Ok(Error::Unauthorized)));

    // El admin pasa la verificación y llega a `update_current_contract_wasm`. El entorno de pruebas
    // no tiene un wasm nuevo que subir, así que la llamada falla en la red, no por autorización.
    let res = c.try_upgrade(&admin, &hash);
    assert!(
        !matches!(res, Err(Ok(Error::Unauthorized))),
        "el admin no debe recibir Unauthorized"
    );
    assert!(res.is_err(), "sin wasm subido la red rechaza el cambio");
}
