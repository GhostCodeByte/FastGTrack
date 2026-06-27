use std::{
    sync::Mutex,
    thread,
    time::Duration,
};

use anyhow::{Context, Result};
use jni::{
    objects::{JObject, JString, JValue},
    sys::{jboolean, jint},
    JNIEnv, JavaVM,
};

use crate::WorkoutNotificationView;

const CHANNEL_ID: &str = "fastgtrack_workout";
const NOTIFICATION_ID: jint = 4217;
const ACTION_PREFIX: &str = "com.fastgtrack.app.";
const FLAG_UPDATE_CURRENT: jint = 0x0800_0000;
const FLAG_IMMUTABLE: jint = 0x0400_0000;
const ANDROID_INFO_ICON: jint = 17301659;

#[derive(Clone, Copy)]
struct Runtime {
    vm: usize,
    activity: usize,
}

static RUNTIME: Mutex<Option<Runtime>> = Mutex::new(None);

pub fn init(app: &slint::android::AndroidApp) -> Result<()> {
    *RUNTIME.lock().unwrap() = Some(Runtime {
        vm: app.vm_as_ptr() as usize,
        activity: app.activity_as_ptr() as usize,
    });
    with_env(|env, activity| {
        request_post_notifications(env, &activity)?;
        ensure_channel(env, &activity)
    })
}

pub fn show_workout_notification(view: WorkoutNotificationView) -> Result<()> {
    with_env(|env, activity| {
        ensure_channel(env, &activity)?;
        let manager = system_service(env, &activity, "notification")?;
        let channel_id = string_object(env, CHANNEL_ID)?;
        let builder = env.new_object(
            "android/app/Notification$Builder",
            "(Landroid/content/Context;Ljava/lang/String;)V",
            &[JValue::Object(&activity), JValue::Object(&channel_id)],
        )?;
        let icon = set_small_icon(env, &activity, &builder)?;

        call_builder_text(env, &builder, "setContentTitle", &view.title)?;
        call_builder_text(env, &builder, "setContentText", &view.text)?;
        call_builder_text(env, &builder, "setSubText", "FastGTrack")?;
        call_builder_bool(env, &builder, "setOngoing", true)?;
        call_builder_bool(env, &builder, "setOnlyAlertOnce", true)?;
        call_builder_bool(env, &builder, "setShowWhen", false)?;
        call_builder_string(env, &builder, "setCategory", "status")?;

        let content_intent = pending_activity_intent(env, &activity, "OPEN", 0)?;
        env.call_method(
            &builder,
            "setContentIntent",
            "(Landroid/app/PendingIntent;)Landroid/app/Notification$Builder;",
            &[JValue::Object(&content_intent)],
        )?;

        let style = env.new_object("android/app/Notification$BigTextStyle", "()V", &[])?;
        let detail = string_object(env, &view.detail)?;
        env.call_method(
            &style,
            "bigText",
            "(Ljava/lang/CharSequence;)Landroid/app/Notification$BigTextStyle;",
            &[JValue::Object(&detail)],
        )?;
        env.call_method(
            &builder,
            "setStyle",
            "(Landroid/app/Notification$Style;)Landroid/app/Notification$Builder;",
            &[JValue::Object(&style)],
        )?;

        if view.show_rep_done {
            add_action(env, &activity, &builder, icon, "Rep Done", "REP_DONE", 1)?;
        }
        if view.show_pause_rest {
            if view.rest_paused {
                add_action(env, &activity, &builder, icon, "Resume Rest", "RESUME_REST", 2)?;
            } else {
                add_action(env, &activity, &builder, icon, "Pause Rest", "PAUSE_REST", 2)?;
            }
        }
        if view.show_end_rest {
            add_action(env, &activity, &builder, icon, "End Rest", "END_REST", 3)?;
        }

        let notification = env
            .call_method(&builder, "build", "()Landroid/app/Notification;", &[])?
            .l()?;
        env.call_method(
            manager,
            "notify",
            "(ILandroid/app/Notification;)V",
            &[JValue::Int(NOTIFICATION_ID), JValue::Object(&notification)],
        )?;
        Ok(())
    })
}

pub fn cancel_workout_notification() -> Result<()> {
    with_env(|env, activity| {
        let manager = system_service(env, &activity, "notification")?;
        env.call_method(manager, "cancel", "(I)V", &[JValue::Int(NOTIFICATION_ID)])?;
        Ok(())
    })
}

pub fn take_pending_action() -> Result<Option<String>> {
    with_env(|env, activity| {
        let intent = env
            .call_method(&activity, "getIntent", "()Landroid/content/Intent;", &[])?
            .l()?;
        if intent.is_null() {
            return Ok(None);
        }
        let action = env
            .call_method(&intent, "getAction", "()Ljava/lang/String;", &[])?
            .l()?;
        if action.is_null() {
            return Ok(None);
        }

        let action: String = env.get_string(&JString::from(action))?.into();
        let Some(short_action) = action.strip_prefix(ACTION_PREFIX) else {
            return Ok(None);
        };
        clear_activity_intent(env, &activity)?;
        Ok(Some(short_action.to_string()))
    })
}

pub fn play_alert(sound: bool, vibrate: bool, audio_focus: &str) -> Result<()> {
    with_env(|env, activity| {
        if sound && audio_focus != "Keep" {
            request_audio_focus(env, &activity, audio_focus)?;
            abandon_audio_focus_later();
        }
        if sound {
            play_default_notification_sound(env, &activity)?;
        }
        if vibrate {
            vibrate_once(env, &activity)?;
        }
        Ok(())
    })
}

fn with_env<T, F>(f: F) -> Result<T>
where
    F: for<'local> FnOnce(&mut JNIEnv<'local>, JObject<'local>) -> Result<T>,
{
    let runtime = RUNTIME
        .lock()
        .unwrap()
        .context("Android notification runtime is not initialized")?;
    let vm = unsafe { JavaVM::from_raw(runtime.vm as *mut jni::sys::JavaVM) }?;
    let mut env = vm.attach_current_thread()?;
    let activity = unsafe { JObject::from_raw(runtime.activity as jni::sys::jobject) };
    let result = f(&mut env, activity);
    if env.exception_check().unwrap_or(false) {
        let _ = env.exception_describe();
        let _ = env.exception_clear();
    }
    result
}

fn ensure_channel<'local>(env: &mut JNIEnv<'local>, activity: &JObject<'local>) -> Result<()> {
    let manager = system_service(env, activity, "notification")?;
    let id = string_object(env, CHANNEL_ID)?;
    let name = string_object(env, "Workout status")?;
    let channel = env.new_object(
        "android/app/NotificationChannel",
        "(Ljava/lang/String;Ljava/lang/CharSequence;I)V",
        &[JValue::Object(&id), JValue::Object(&name), JValue::Int(2)],
    )?;
    let description = string_object(env, "Persistent FastGTrack workout controls")?;
    env.call_method(
        &channel,
        "setDescription",
        "(Ljava/lang/String;)V",
        &[JValue::Object(&description)],
    )?;
    env.call_method(
        &channel,
        "enableVibration",
        "(Z)V",
        &[JValue::Bool(false as jboolean)],
    )?;
    env.call_method(
        &channel,
        "setSound",
        "(Landroid/net/Uri;Landroid/media/AudioAttributes;)V",
        &[
            JValue::Object(&JObject::null()),
            JValue::Object(&JObject::null()),
        ],
    )?;
    env.call_method(
        manager,
        "createNotificationChannel",
        "(Landroid/app/NotificationChannel;)V",
        &[JValue::Object(&channel)],
    )?;
    Ok(())
}

fn request_post_notifications(env: &mut JNIEnv<'_>, activity: &JObject<'_>) -> Result<()> {
    if sdk_int(env)? < 33 {
        return Ok(());
    }
    let permission = string_object(env, "android.permission.POST_NOTIFICATIONS")?;
    let string_class = env.find_class("java/lang/String")?;
    let permissions = env.new_object_array(1, string_class, JObject::null())?;
    env.set_object_array_element(&permissions, 0, permission)?;
    env.call_method(
        activity,
        "requestPermissions",
        "([Ljava/lang/String;I)V",
        &[JValue::Object(&permissions), JValue::Int(4218)],
    )?;
    Ok(())
}

fn add_action<'local>(
    env: &mut JNIEnv<'local>,
    activity: &JObject<'local>,
    builder: &JObject<'local>,
    icon: jint,
    label: &str,
    action: &str,
    request_code: jint,
) -> Result<()> {
    let title = string_object(env, label)?;
    let pending_intent = pending_activity_intent(env, activity, action, request_code)?;
    env.call_method(
        builder,
        "addAction",
        "(ILjava/lang/CharSequence;Landroid/app/PendingIntent;)Landroid/app/Notification$Builder;",
        &[
            JValue::Int(icon),
            JValue::Object(&title),
            JValue::Object(&pending_intent),
        ],
    )?;
    Ok(())
}

fn pending_activity_intent<'local>(
    env: &mut JNIEnv<'local>,
    activity: &JObject<'local>,
    action: &str,
    request_code: jint,
) -> Result<JObject<'local>> {
    let class = env.call_method(activity, "getClass", "()Ljava/lang/Class;", &[])?.l()?;
    let intent = env.new_object(
        "android/content/Intent",
        "(Landroid/content/Context;Ljava/lang/Class;)V",
        &[JValue::Object(activity), JValue::Object(&class)],
    )?;
    let full_action = string_object(env, &format!("{ACTION_PREFIX}{action}"))?;
    env.call_method(
        &intent,
        "setAction",
        "(Ljava/lang/String;)Landroid/content/Intent;",
        &[JValue::Object(&full_action)],
    )?;
    let pending_intent = env
        .call_static_method(
            "android/app/PendingIntent",
            "getActivity",
            "(Landroid/content/Context;ILandroid/content/Intent;I)Landroid/app/PendingIntent;",
            &[
                JValue::Object(activity),
                JValue::Int(request_code),
                JValue::Object(&intent),
                JValue::Int(FLAG_UPDATE_CURRENT | FLAG_IMMUTABLE),
            ],
        )?
        .l()?;
    Ok(pending_intent)
}

fn clear_activity_intent(env: &mut JNIEnv<'_>, activity: &JObject<'_>) -> Result<()> {
    let class = env.call_method(activity, "getClass", "()Ljava/lang/Class;", &[])?.l()?;
    let intent = env.new_object(
        "android/content/Intent",
        "(Landroid/content/Context;Ljava/lang/Class;)V",
        &[JValue::Object(activity), JValue::Object(&class)],
    )?;
    env.call_method(
        activity,
        "setIntent",
        "(Landroid/content/Intent;)V",
        &[JValue::Object(&intent)],
    )?;
    Ok(())
}

fn app_icon(env: &mut JNIEnv<'_>, activity: &JObject<'_>) -> Result<jint> {
    let app_info = env
        .call_method(
            activity,
            "getApplicationInfo",
            "()Landroid/content/pm/ApplicationInfo;",
            &[],
        )?
        .l()?;
    Ok(env.get_field(app_info, "icon", "I")?.i()?)
}

fn set_small_icon<'local>(
    env: &mut JNIEnv<'local>,
    activity: &JObject<'local>,
    builder: &JObject<'local>,
) -> Result<jint> {
    let app_icon = app_icon(env, activity).unwrap_or(0);
    if app_icon > 0 {
        call_builder_int(env, builder, "setSmallIcon", app_icon)?;
        return Ok(app_icon);
    }

    let package = string_object(env, "android")?;
    let icon = env
        .call_static_method(
            "android/graphics/drawable/Icon",
            "createWithResource",
            "(Ljava/lang/String;I)Landroid/graphics/drawable/Icon;",
            &[JValue::Object(&package), JValue::Int(ANDROID_INFO_ICON)],
        )?
        .l()?;
    env.call_method(
        builder,
        "setSmallIcon",
        "(Landroid/graphics/drawable/Icon;)Landroid/app/Notification$Builder;",
        &[JValue::Object(&icon)],
    )?;
    Ok(0)
}

fn call_builder_text(
    env: &mut JNIEnv<'_>,
    builder: &JObject<'_>,
    method: &str,
    value: &str,
) -> Result<()> {
    let text = string_object(env, value)?;
    env.call_method(
        builder,
        method,
        "(Ljava/lang/CharSequence;)Landroid/app/Notification$Builder;",
        &[JValue::Object(&text)],
    )?;
    Ok(())
}

fn call_builder_string(
    env: &mut JNIEnv<'_>,
    builder: &JObject<'_>,
    method: &str,
    value: &str,
) -> Result<()> {
    let text = string_object(env, value)?;
    env.call_method(
        builder,
        method,
        "(Ljava/lang/String;)Landroid/app/Notification$Builder;",
        &[JValue::Object(&text)],
    )?;
    Ok(())
}

fn call_builder_bool(
    env: &mut JNIEnv<'_>,
    builder: &JObject<'_>,
    method: &str,
    value: bool,
) -> Result<()> {
    env.call_method(
        builder,
        method,
        "(Z)Landroid/app/Notification$Builder;",
        &[JValue::Bool(value as jboolean)],
    )?;
    Ok(())
}

fn call_builder_int(
    env: &mut JNIEnv<'_>,
    builder: &JObject<'_>,
    method: &str,
    value: jint,
) -> Result<()> {
    env.call_method(
        builder,
        method,
        "(I)Landroid/app/Notification$Builder;",
        &[JValue::Int(value)],
    )?;
    Ok(())
}

fn play_default_notification_sound(env: &mut JNIEnv<'_>, activity: &JObject<'_>) -> Result<()> {
    let uri = env
        .call_static_method(
            "android/media/RingtoneManager",
            "getDefaultUri",
            "(I)Landroid/net/Uri;",
            &[JValue::Int(2)],
        )?
        .l()?;
    if uri.is_null() {
        return Ok(());
    }
    let ringtone = env
        .call_static_method(
            "android/media/RingtoneManager",
            "getRingtone",
            "(Landroid/content/Context;Landroid/net/Uri;)Landroid/media/Ringtone;",
            &[JValue::Object(activity), JValue::Object(&uri)],
        )?
        .l()?;
    if !ringtone.is_null() {
        env.call_method(ringtone, "play", "()V", &[])?;
    }
    Ok(())
}

fn vibrate_once<'local>(env: &mut JNIEnv<'local>, activity: &JObject<'local>) -> Result<()> {
    let vibrator = system_service(env, activity, "vibrator")?;
    if sdk_int(env)? >= 26 {
        let effect = env
            .call_static_method(
                "android/os/VibrationEffect",
                "createOneShot",
                "(JI)Landroid/os/VibrationEffect;",
                &[JValue::Long(180), JValue::Int(-1)],
            )?
            .l()?;
        env.call_method(
            vibrator,
            "vibrate",
            "(Landroid/os/VibrationEffect;)V",
            &[JValue::Object(&effect)],
        )?;
    } else {
        env.call_method(vibrator, "vibrate", "(J)V", &[JValue::Long(180)])?;
    }
    Ok(())
}

fn request_audio_focus<'local>(
    env: &mut JNIEnv<'local>,
    activity: &JObject<'local>,
    audio_focus: &str,
) -> Result<()> {
    let manager = system_service(env, activity, "audio")?;
    let focus_gain = if audio_focus == "Pause" { 2 } else { 3 };
    env.call_method(
        manager,
        "requestAudioFocus",
        "(Landroid/media/AudioManager$OnAudioFocusChangeListener;II)I",
        &[
            JValue::Object(&JObject::null()),
            JValue::Int(3),
            JValue::Int(focus_gain),
        ],
    )?;
    Ok(())
}

fn abandon_audio_focus_later() {
    thread::spawn(|| {
        thread::sleep(Duration::from_millis(1800));
        let _ = with_env(|env, activity| {
            let manager = system_service(env, &activity, "audio")?;
            env.call_method(
                manager,
                "abandonAudioFocus",
                "(Landroid/media/AudioManager$OnAudioFocusChangeListener;)I",
                &[JValue::Object(&JObject::null())],
            )?;
            Ok(())
        });
    });
}

fn system_service<'local>(
    env: &mut JNIEnv<'local>,
    activity: &JObject<'local>,
    service: &str,
) -> Result<JObject<'local>> {
    let name = string_object(env, service)?;
    Ok(env
        .call_method(
            activity,
            "getSystemService",
            "(Ljava/lang/String;)Ljava/lang/Object;",
            &[JValue::Object(&name)],
        )?
        .l()?)
}

fn sdk_int(env: &mut JNIEnv<'_>) -> Result<jint> {
    Ok(env
        .get_static_field("android/os/Build$VERSION", "SDK_INT", "I")?
        .i()?)
}

fn string_object<'a>(env: &mut JNIEnv<'a>, value: &str) -> Result<JObject<'a>> {
    Ok(JObject::from(env.new_string(value)?))
}
