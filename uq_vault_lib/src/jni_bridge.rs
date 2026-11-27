// Pont JNI Android <-> ffi.rs (ABI C).
//
// Le module Kotlin `expo.modules.uqnode.UqNodeModule` declare des
// `external fun nativeStart/nativeStop/nativeTunnelUrl/nativeHealthJson/
// nativePairsJson`. JNI resout les symboles par convention de nommage :
//   Java_<package_mangled>_<Classe>_<methode>
// soit Java_expo_modules_uqnode_UqNodeModule_nativeStart, etc.
//
// Ce fichier materialise ces symboles et les traduit vers l'ABI C
// uq_node_* de ffi.rs. Configure uniquement pour target_os = "android".

use std::ffi::{CStr, CString};

use jni::objects::{JClass, JString};
use jni::sys::{jdouble, jint, jstring};
use jni::JNIEnv;

use crate::ffi;

fn jstr_to_string(env: &mut JNIEnv, s: &JString) -> String {
    env.get_string(s)
        .map(|js| js.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn string_vers_jstring(env: &mut JNIEnv, texte: &str) -> jstring {
    match env.new_string(texte) {
        Ok(js) => js.into_raw() as jstring,
        Err(_) => std::ptr::null_mut(),
    }
}

/// char* C (fuite documentee ~100o/appel dans ffi.rs) -> jstring.
fn cstr_vers_jstring(env: &mut JNIEnv, ptr: *mut std::os::raw::c_char) -> jstring {
    if ptr.is_null() {
        return std::ptr::null_mut();
    }
    let texte = unsafe { CStr::from_ptr(ptr) }
        .to_string_lossy()
        .into_owned();
    string_vers_jstring(env, &texte)
}

fn cstring(s: &str) -> CString {
    CString::new(s).unwrap_or_else(|_| CString::new("").unwrap())
}

#[no_mangle]
pub extern "system" fn Java_expo_modules_uqnode_UqNodeModule_nativeStart(
    mut env: JNIEnv,
    _class: JClass,
    master: JString,
    uq: JString,
    secret: JString,
    jwt: JString,
    stake: jdouble,
    port: jint,
    rayon_km: jdouble,
    sans_tunnel: jint,
    sans_serveur: jint,
) -> jint {
    let master = cstring(&jstr_to_string(&mut env, &master));
    let uq = cstring(&jstr_to_string(&mut env, &uq));
    let secret = cstring(&jstr_to_string(&mut env, &secret));
    let jwt = cstring(&jstr_to_string(&mut env, &jwt));

    ffi::uq_node_start(
        master.as_ptr(),
        uq.as_ptr(),
        secret.as_ptr(),
        jwt.as_ptr(),
        stake as f64,
        port as u16,
        rayon_km as f64,
        sans_tunnel as i32,
        sans_serveur as i32,
    )
}

#[no_mangle]
pub extern "system" fn Java_expo_modules_uqnode_UqNodeModule_nativeStop(
    _env: JNIEnv,
    _class: JClass,
) {
    ffi::uq_node_stop();
}

#[no_mangle]
pub extern "system" fn Java_expo_modules_uqnode_UqNodeModule_nativeTunnelUrl(
    mut env: JNIEnv,
    _class: JClass,
) -> jstring {
    let ptr = ffi::uq_node_tunnel_url();
    cstr_vers_jstring(&mut env, ptr)
}

#[no_mangle]
pub extern "system" fn Java_expo_modules_uqnode_UqNodeModule_nativeHealthJson(
    mut env: JNIEnv,
    _class: JClass,
) -> jstring {
    let ptr = ffi::uq_node_health_json();
    cstr_vers_jstring(&mut env, ptr)
}

#[no_mangle]
pub extern "system" fn Java_expo_modules_uqnode_UqNodeModule_nativePairsJson(
    mut env: JNIEnv,
    _class: JClass,
    rayon_km: jdouble,
) -> jstring {
    let ptr = ffi::uq_node_pairs_json(rayon_km as f64);
    cstr_vers_jstring(&mut env, ptr)
}

/// Moteur de recommandation partagé : input JSON → output JSON.
/// Même formule que le serveur (uq_vault_lib::moteur_reco).
#[no_mangle]
pub extern "system" fn Java_expo_modules_uqnode_UqNodeModule_nativeRecoJson(
    mut env: JNIEnv,
    _class: JClass,
    input_json: JString,
) -> jstring {
    let input = cstring(&jstr_to_string(&mut env, &input_json));
    let ptr = ffi::uq_reco_json(input.as_ptr());
    cstr_vers_jstring(&mut env, ptr)
}

// =====================================================================
// Facade JNI standalone — application Kotlin native (sans Expo/RN).
//
// Le module Kotlin `com.anonymous.uqapp.uq.UqRust` declare les memes
// methodes natives ; JNI resout Java_com_anonymous_uqapp_uq_UqRust_*.
// Sert a piloter le noeud (serveur local + tunnels + heartbeat Rust)
// depuis une Activity/Service Kotlin sans passer par le bridge Expo.
// =====================================================================

#[no_mangle]
pub extern "system" fn Java_com_anonymous_uqapp_uq_UqRust_nativeStart(
    mut env: JNIEnv,
    _class: JClass,
    master: JString,
    uq: JString,
    secret: JString,
    jwt: JString,
    stake: jdouble,
    port: jint,
    rayon_km: jdouble,
    sans_tunnel: jint,
    sans_serveur: jint,
) -> jint {
    let master_c = cstring(&jstr_to_string(&mut env, &master));
    let uq_c = cstring(&jstr_to_string(&mut env, &uq));
    let secret_c = cstring(&jstr_to_string(&mut env, &secret));
    let jwt_c = cstring(&jstr_to_string(&mut env, &jwt));
    ffi::uq_node_start(
        master_c.as_ptr(),
        uq_c.as_ptr(),
        secret_c.as_ptr(),
        jwt_c.as_ptr(),
        stake as f64,
        port as u16,
        rayon_km as f64,
        sans_tunnel,
        sans_serveur,
    ) as jint
}

#[no_mangle]
pub extern "system" fn Java_com_anonymous_uqapp_uq_UqRust_nativeStop(
    _env: JNIEnv,
    _class: JClass,
) {
    ffi::uq_node_stop();
}

#[no_mangle]
pub extern "system" fn Java_com_anonymous_uqapp_uq_UqRust_nativeTunnelUrl(
    mut env: JNIEnv,
    _class: JClass,
) -> jstring {
    let ptr = ffi::uq_node_tunnel_url();
    cstr_vers_jstring(&mut env, ptr)
}

#[no_mangle]
pub extern "system" fn Java_com_anonymous_uqapp_uq_UqRust_nativeHealthJson(
    mut env: JNIEnv,
    _class: JClass,
) -> jstring {
    let ptr = ffi::uq_node_health_json();
    cstr_vers_jstring(&mut env, ptr)
}

#[no_mangle]
pub extern "system" fn Java_com_anonymous_uqapp_uq_UqRust_nativePairsJson(
    mut env: JNIEnv,
    _class: JClass,
    rayon_km: jdouble,
) -> jstring {
    let ptr = ffi::uq_node_pairs_json(rayon_km as f64);
    cstr_vers_jstring(&mut env, ptr)
}

#[no_mangle]
pub extern "system" fn Java_com_anonymous_uqapp_uq_UqRust_nativeRecoJson(
    mut env: JNIEnv,
    _class: JClass,
    input_json: JString,
) -> jstring {
    let input = cstring(&jstr_to_string(&mut env, &input_json));
    let ptr = ffi::uq_reco_json(input.as_ptr());
    cstr_vers_jstring(&mut env, ptr)
}
