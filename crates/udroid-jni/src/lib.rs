//! Pembungkus JNI tipis untuk `udroid_core::bridge`. Tidak ada logika di sini
//! (logika & tesnya ada di `udroid-core/src/bridge.rs`).
//! Kelas Kotlin: `dev.udroid.app.Native` (object; method instance).
//! Kesalahan input -> `IllegalArgumentException` di sisi Kotlin.

use jni::objects::{JObject, JString};
use jni::sys::{jfloat, jint, jobjectArray, jstring};
use jni::JNIEnv;
use std::ptr::null_mut;
use udroid_core::bridge;

fn jstr(env: &mut JNIEnv, s: &JString) -> Result<String, String> {
    let js = env.get_string(s).map_err(|e| e.to_string())?;
    Ok(String::from(js))
}

/// String yang boleh null (null -> None).
fn opt_jstr(env: &mut JNIEnv, s: &JString) -> Result<Option<String>, String> {
    if s.as_raw().is_null() {
        Ok(None)
    } else {
        jstr(env, s).map(Some)
    }
}

fn throw(env: &mut JNIEnv, msg: &str) {
    let _ = env.throw_new("java/lang/IllegalArgumentException", msg);
}

fn new_jstring(env: &mut JNIEnv, s: &str) -> Result<jstring, String> {
    env.new_string(s).map(|j| j.into_raw()).map_err(|e| e.to_string())
}

fn str_array(env: &mut JNIEnv, items: &[String]) -> Result<jobjectArray, String> {
    let class = env.find_class("java/lang/String").map_err(|e| e.to_string())?;
    let arr = env
        .new_object_array(items.len() as jint, class, JObject::null())
        .map_err(|e| e.to_string())?;
    for (i, s) in items.iter().enumerate() {
        let js = env.new_string(s).map_err(|e| e.to_string())?;
        env.set_object_array_element(&arr, i as jint, js)
            .map_err(|e| e.to_string())?;
    }
    Ok(arr.into_raw())
}

/// Ubah Result jadi nilai JNI; bila Err -> lempar exception dan kembalikan `fallback`.
fn or_throw<T>(env: &mut JNIEnv, r: Result<T, String>, fallback: T) -> T {
    match r {
        Ok(v) => v,
        Err(m) => {
            throw(env, &m);
            fallback
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_dev_udroid_app_Native_checksumsUrl<'l>(
    mut env: JNIEnv<'l>,
    _this: JObject<'l>,
) -> jstring {
    let r = new_jstring(&mut env, &bridge::checksums_url());
    or_throw(&mut env, r, null_mut())
}

/// Null bila ABI tidak didukung.
#[no_mangle]
pub extern "system" fn Java_dev_udroid_app_Native_tarballName<'l>(
    mut env: JNIEnv<'l>,
    _this: JObject<'l>,
    abi: JString<'l>,
) -> jstring {
    let r = (|| {
        let abi = jstr(&mut env, &abi)?;
        match bridge::tarball_name_for_abi(&abi) {
            Some(n) => new_jstring(&mut env, &n),
            None => Ok(null_mut()),
        }
    })();
    or_throw(&mut env, r, null_mut())
}

/// Null bila hash tidak ditemukan di isi SHA256SUMS.
#[no_mangle]
pub extern "system" fn Java_dev_udroid_app_Native_findChecksum<'l>(
    mut env: JNIEnv<'l>,
    _this: JObject<'l>,
    sums: JString<'l>,
    abi: JString<'l>,
) -> jstring {
    let r = (|| {
        let sums = jstr(&mut env, &sums)?;
        let abi = jstr(&mut env, &abi)?;
        match bridge::find_tarball_checksum(&sums, &abi) {
            Some(h) => new_jstring(&mut env, &h),
            None => Ok(null_mut()),
        }
    })();
    or_throw(&mut env, r, null_mut())
}

#[no_mangle]
pub extern "system" fn Java_dev_udroid_app_Native_planInstall<'l>(
    mut env: JNIEnv<'l>,
    _this: JObject<'l>,
    base_dir: JString<'l>,
    abi: JString<'l>,
    sha256: JString<'l>,
) -> jobjectArray {
    let r = (|| {
        let base = jstr(&mut env, &base_dir)?;
        let abi = jstr(&mut env, &abi)?;
        let sha = jstr(&mut env, &sha256)?;
        let plan = bridge::plan_install(&base, &abi, &sha)?;
        str_array(&mut env, &plan)
    })();
    or_throw(&mut env, r, null_mut())
}

#[no_mangle]
pub extern "system" fn Java_dev_udroid_app_Native_overallPercent<'l>(
    mut env: JNIEnv<'l>,
    _this: JObject<'l>,
    base_dir: JString<'l>,
    abi: JString<'l>,
    sha256: JString<'l>,
    step: jint,
    fraction: jfloat,
) -> jint {
    let r = (|| {
        let base = jstr(&mut env, &base_dir)?;
        let abi = jstr(&mut env, &abi)?;
        let sha = jstr(&mut env, &sha256)?;
        bridge::overall_percent(&base, &abi, &sha, step, fraction).map(|p| p as jint)
    })();
    or_throw(&mut env, r, 0)
}

/// `sharedStorage`, `x11Dir`, `command` boleh null.
#[no_mangle]
pub extern "system" fn Java_dev_udroid_app_Native_prootShellArgs<'l>(
    mut env: JNIEnv<'l>,
    _this: JObject<'l>,
    proot_bin: JString<'l>,
    rootfs: JString<'l>,
    shared_storage: JString<'l>,
    x11_dir: JString<'l>,
    command: JString<'l>,
) -> jobjectArray {
    let r = (|| {
        let proot = jstr(&mut env, &proot_bin)?;
        let root = jstr(&mut env, &rootfs)?;
        let storage = opt_jstr(&mut env, &shared_storage)?;
        let x11 = opt_jstr(&mut env, &x11_dir)?;
        let cmd = opt_jstr(&mut env, &command)?;
        let args = bridge::proot_shell_args(
            &proot,
            &root,
            storage.as_deref(),
            x11.as_deref(),
            cmd.as_deref(),
        );
        str_array(&mut env, &args)
    })();
    or_throw(&mut env, r, null_mut())
}

#[no_mangle]
pub extern "system" fn Java_dev_udroid_app_Native_prootExtractArgs<'l>(
    mut env: JNIEnv<'l>,
    _this: JObject<'l>,
    proot_bin: JString<'l>,
    archive: JString<'l>,
    dest: JString<'l>,
) -> jobjectArray {
    let r = (|| {
        let proot = jstr(&mut env, &proot_bin)?;
        let arc = jstr(&mut env, &archive)?;
        let dst = jstr(&mut env, &dest)?;
        str_array(&mut env, &bridge::proot_extract_args(&proot, &arc, &dst))
    })();
    or_throw(&mut env, r, null_mut())
}

#[no_mangle]
pub extern "system" fn Java_dev_udroid_app_Native_prootEnv<'l>(
    mut env: JNIEnv<'l>,
    _this: JObject<'l>,
    tmp_dir: JString<'l>,
    loader: JString<'l>,
) -> jobjectArray {
    let r = (|| {
        let tmp = jstr(&mut env, &tmp_dir)?;
        let ld = jstr(&mut env, &loader)?;
        str_array(&mut env, &bridge::proot_env(&tmp, &ld))
    })();
    or_throw(&mut env, r, null_mut())
}
