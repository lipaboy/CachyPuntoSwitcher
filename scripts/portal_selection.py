"""KDE Wayland selection input helper used by the Rust CLI."""

import os
import struct
import subprocess
import sys
import time
import uuid
from pathlib import Path

import dbus
from dbus.mainloop.glib import DBusGMainLoop
from gi.repository import GLib


PORTAL_NAME = "org.freedesktop.portal.Desktop"
PORTAL_PATH = "/org/freedesktop/portal/desktop"
REMOTE = "org.freedesktop.portal.RemoteDesktop"
REQUEST = "org.freedesktop.portal.Request"
SESSION = "org.freedesktop.portal.Session"
APP_ID = "net.local.punto-linux"


def trace(message):
    try:
        path = portal_token_path().parent / "last-run.log"
        path.parent.mkdir(mode=0o700, parents=True, exist_ok=True)
        with path.open("a", encoding="utf-8") as log:
            log.write(f"{time.strftime('%Y-%m-%d %H:%M:%S')} {message}\n")
        path.chmod(0o600)
    except Exception:
        pass


def dictionary(values=None):
    return dbus.Dictionary(values or {}, signature="sv")


def wait_request(bus, call):
    loop = GLib.MainLoop()
    response = {}

    def received(code, results):
        response["code"] = int(code)
        response["results"] = results
        loop.quit()

    request_path = str(call())
    bus.add_signal_receiver(
        received,
        signal_name="Response",
        dbus_interface=REQUEST,
        path=request_path,
    )
    timeout_id = GLib.timeout_add_seconds(60, lambda: (loop.quit(), False)[1])
    loop.run()
    if GLib.MainContext.default().find_source_by_id(timeout_id):
        GLib.source_remove(timeout_id)
    bus.remove_signal_receiver(
        received,
        signal_name="Response",
        dbus_interface=REQUEST,
        path=request_path,
    )
    if "results" not in response:
        raise RuntimeError("KDE portal did not answer the permission request within 60 seconds")
    if response.get("code") != 0:
        raise RuntimeError("KDE permission request was cancelled or denied")
    return response["results"]


def clipboard_text():
    for mime_type in ("text/plain;charset=utf-8", "text/plain", "UTF8_STRING"):
        result = subprocess.run(
            ["wl-paste", "--type", mime_type, "--no-newline"],
            stdout=subprocess.PIPE,
            stderr=subprocess.DEVNULL,
        )
        if result.returncode == 0:
            return result.stdout
    return None


def clipboard_types():
    result = subprocess.run(
        ["wl-paste", "--list-types"], stdout=subprocess.PIPE, stderr=subprocess.DEVNULL
    )
    if result.returncode != 0:
        return []
    return result.stdout.decode("ascii", errors="ignore").splitlines()


def clipboard_mime(mime_type):
    result = subprocess.run(
        ["wl-paste", "--type", mime_type],
        stdout=subprocess.PIPE,
        stderr=subprocess.DEVNULL,
    )
    if result.returncode != 0:
        return None
    return result.stdout


def restore_clipboard(old_text, old_uri_list):
    if old_text is None:
        if old_uri_list is not None:
            subprocess.run(
                ["wl-copy", "--type", "text/uri-list"],
                input=old_uri_list,
                check=True,
            )
        else:
            subprocess.run(["wl-copy", "--clear"], check=True)
    else:
        subprocess.run(["wl-copy"], input=old_text, check=True)


def key_event(remote, session, keysym, state):
    options = dictionary()
    remote.NotifyKeyboardKeysym(
        session, options, dbus.Int32(keysym), dbus.UInt32(state)
    )


def press(remote, session, keysym, held):
    key_event(remote, session, keysym, 1)
    held.add(keysym)
    key_event(remote, session, keysym, 0)
    held.discard(keysym)


def copy_selection(remote, session, held):
    send_control_shortcut(remote, session, ord("c"), held)


def send_control_shortcut(remote, session, key, held):
    ctrl = 0xFFE3  # Control_L
    key_event(remote, session, ctrl, 1)
    held.add(ctrl)
    try:
        press(remote, session, key, held)
    finally:
        key_event(remote, session, ctrl, 0)
        held.discard(ctrl)


def paste_replacement(remote, session, replacement, old_text, old_uri_list, held):
    subprocess.run(["wl-copy"], input=replacement, check=True)
    trace(f"converted text placed on clipboard; bytes={len(replacement)}")
    time.sleep(0.15)
    send_control_shortcut(remote, session, ord("v"), held)
    time.sleep(0.75)
    restore_clipboard(old_text, old_uri_list)
    trace("replacement pasted and previous clipboard restored")


def portal_token_path():
    state_home = Path(
        os.environ.get("XDG_STATE_HOME", str(Path.home() / ".local" / "state"))
    )
    return state_home / "punto-linux" / "portal-token"


def main():
    trace("helper started")
    old_types = clipboard_types()
    old_text = clipboard_text()
    old_uri_list = clipboard_mime("text/uri-list") if "text/uri-list" in old_types else None
    trace(f"clipboard inspected; mime-types={','.join(old_types) or '(none)'}")
    if old_text is None and old_types and old_uri_list is None:
        raise RuntimeError("current clipboard is not plain text or a file list; refusing to replace it")

    DBusGMainLoop(set_as_default=True)
    bus = dbus.SessionBus()
    registry = dbus.Interface(
        bus.get_object("org.freedesktop.portal.Desktop", "/org/freedesktop/portal/desktop"),
        "org.freedesktop.host.portal.Registry",
    )
    try:
        registry.Register(APP_ID, dictionary())
        trace("registered portal application id")
    except dbus.DBusException as error:
        if "already" not in str(error).lower() and "associated" not in str(error).lower():
            raise
        trace("portal application id was already registered")

    portal_object = bus.get_object(PORTAL_NAME, PORTAL_PATH)
    remote = dbus.Interface(portal_object, REMOTE)
    token = "punto_" + uuid.uuid4().hex
    trace("creating remote-desktop session")
    create_results = wait_request(
        bus,
        lambda: remote.CreateSession(
            dictionary(
                {
                    "handle_token": dbus.String("create_" + token),
                    "session_handle_token": dbus.String("session_" + token),
                }
            )
        ),
    )
    session = dbus.ObjectPath(str(create_results["session_handle"]))
    trace("remote-desktop session created")
    held_keys = set()

    try:
        token_path = portal_token_path()
        restore_token = None
        try:
            restore_token = token_path.read_text(encoding="utf-8").strip() or None
        except FileNotFoundError:
            pass

        select_options = {
            "types": dbus.UInt32(1),  # Keyboard only.
            "persist_mode": dbus.UInt32(2),  # Until the user revokes permission.
            "handle_token": dbus.String("select_" + token),
        }
        if restore_token:
            select_options["restore_token"] = dbus.String(restore_token)
        wait_request(
            bus,
            lambda: remote.SelectDevices(
                session,
                dictionary(select_options),
            ),
        )
        trace("keyboard device selected")
        started = wait_request(
            bus,
            lambda: remote.Start(
                session,
                "",
                dictionary({"handle_token": dbus.String("start_" + token)}),
            ),
        )
        if not int(started.get("devices", 0)) & 1:
            raise RuntimeError("KDE did not grant keyboard control")
        trace("keyboard control granted")
        new_token = str(started.get("restore_token", ""))
        if new_token:
            token_path.parent.mkdir(mode=0o700, parents=True, exist_ok=True)
            token_path.parent.chmod(0o700)
            token_path.write_text(new_token, encoding="utf-8")
            token_path.chmod(0o600)

        # Give focus time to return to the application that owns the selection.
        time.sleep(0.2)
        # Clear any previous clipboard contents so copying the same text still
        # produces a fresh clipboard offer that we can identify reliably.
        subprocess.run(["wl-copy", "--clear"], check=True)
        copy_selection(remote, session, held_keys)
        trace("sent internal copy shortcut")
        time.sleep(0.15)
        selected = clipboard_text()
        restore_clipboard(old_text, old_uri_list)
        if selected is None or not selected:
            raise RuntimeError("no selected text was copied")
        trace(f"selection copied and previous clipboard restored; bytes={len(selected)}")
        sys.stdout.buffer.write(struct.pack(">Q", len(selected)))
        sys.stdout.buffer.write(selected)
        sys.stdout.buffer.flush()

        header = sys.stdin.buffer.read(8)
        if len(header) != 8:
            return
        size = struct.unpack(">Q", header)[0]
        replacement = sys.stdin.buffer.read(size)
        if len(replacement) != size:
            return
        if not replacement:
            return
        replacement.decode("utf-8")
        paste_replacement(remote, session, replacement, old_text, old_uri_list, held_keys)
    finally:
        for keysym in tuple(held_keys):
            try:
                key_event(remote, session, keysym, 0)
            except Exception:
                pass
        held_keys.clear()
        session_iface = dbus.Interface(bus.get_object(PORTAL_NAME, session), SESSION)
        session_iface.Close()


try:
    main()
except Exception as error:
    trace(f"error: {error}")
    print("punto-linux input portal:", error, file=sys.stderr)
    sys.exit(1)
