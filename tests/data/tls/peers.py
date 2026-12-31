# ==========================================================================
# KELORIN / Difficult TLS servers
#
# File     : tests/data/tls/peers.py
# Purpose  : Serve good and bad certificates, and break the protocol or the
#            stream in ways that a client must notice.
# Contract : Arguments are a directory of PEM files and a file that receives one
#            line with name and port per server. Loopback only. The process ends
#            at the end of its input, with an error status if any request ever
#            arrived in plain text.
#
# © Orbis Elite, Inc.
# ==========================================================================

import os
import socket
import ssl
import struct
import sys
import threading

FILES, PORTS = sys.argv[1:3]
SECRET = b"secret-request"
leaked = []


def read_request(peer):
    data = b""
    while b"\r\n\r\n" not in data:
        part = peer.recv(65536)
        if not part:
            return b""
        data += part
    return data


def answer(peer, path):
    ending = "clean"
    if path == b"/length":
        reply = b"Content-Length: 5\r\n\r\nhello"
    elif path.startswith(b"/large/"):
        large = bytes(range(256)) * int(path[7:])
        reply = b"Content-Length: %d\r\n\r\n" % len(large) + large
    elif path == b"/close":
        reply = b"\r\nuntil close"
    elif path == b"/cut":
        reply, ending = b"\r\nuntil clo", "cut"
    elif path == b"/short":
        reply = b"Content-Length: 50\r\n\r\nhello"
    elif path == b"/short-cut":
        reply, ending = b"Content-Length: 50\r\n\r\nhello", "cut"
    elif path == b"/late-cut":
        reply, ending = b"Content-Length: 5\r\n\r\nhello", "cut"
    elif path == b"/stall":
        reply, ending = b"Content-Length: 50\r\n\r\nhello", "stall"
    else:
        reply = b"Content-Length: 0\r\n\r\n"
    peer.sendall(b"HTTP/1.1 200 OK\r\n" + reply)
    if ending == "clean":
        peer.unwrap()
    elif ending == "stall":
        peer.recv(1)


def encrypted(certificate, key):
    context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
    context.load_cert_chain(os.path.join(FILES, certificate), os.path.join(FILES, key))

    def serve(peer):
        with context.wrap_socket(peer, server_side=True) as channel:
            request = read_request(channel)
            if request:
                answer(channel, request.split(b" ")[1])

    return serve


# The peers below never use a TLS library, so that they can stop anywhere.


def hello(peer):
    data = peer.recv(65536)
    if SECRET in data or data[:1] != b"\x16":
        leaked.append(data)
    return data


def listen_on(peer):
    while True:
        data = peer.recv(65536)
        if not data:
            return
        if SECRET in data:
            leaked.append(data)


def server_hello(version):
    body = version + bytes(32) + b"\x00\x00\x2f\x00"
    message = b"\x02" + struct.pack(">I", len(body))[1:] + body
    return b"\x16" + version + struct.pack(">H", len(message)) + message


def old(peer):
    hello(peer)
    peer.sendall(server_hello(b"\x03\x02"))
    listen_on(peer)


def plain(peer):
    hello(peer)
    peer.sendall(b"HTTP/1.1 400 Bad Request\r\nContent-Length: 4\r\n\r\nno\r\n")
    listen_on(peer)


def silent(peer):
    listen_on(peer)


def half(peer):
    hello(peer)
    peer.sendall(server_hello(b"\x03\x03")[:20])
    listen_on(peer)


def leave(peer):
    hello(peer)


def refuse(peer):
    hello(peer)
    peer.sendall(b"\x15\x03\x03\x00\x02\x02\x28")
    listen_on(peer)


def serve_all(listener, serve):
    def one(peer):
        with peer:
            peer.settimeout(60)
            try:
                serve(peer)
            except (OSError, ValueError):
                pass

    while True:
        threading.Thread(target=one, args=(listener.accept()[0],), daemon=True).start()


with open(os.path.join(FILES, "deep-chain.pem"), "wb") as chain:
    for name in ("deep.pem", "inter.pem"):
        with open(os.path.join(FILES, name), "rb") as part:
            chain.write(part.read())

SERVERS = {"chain": encrypted("deep-chain.pem", "deep.key")}
for name in ("good", "wrong", "expired", "future", "self", "unknown", "deep", "purpose", "plain"):
    SERVERS[name] = encrypted(name + ".pem", name + ".key")
SERVERS["nameless"] = SERVERS.pop("plain")
SERVERS.update({"old": old, "plain": plain, "silent": silent, "half": half, "leave": leave, "refuse": refuse})

lines = []
for name, serve in SERVERS.items():
    listener = socket.create_server(("127.0.0.1", 0), backlog=128)
    lines.append("%s %d\n" % (name, listener.getsockname()[1]))
    threading.Thread(target=serve_all, args=(listener, serve), daemon=True).start()
with open(PORTS + ".new", "w", encoding="ascii") as output:
    output.write("".join(lines))
os.rename(PORTS + ".new", PORTS)
sys.stdin.read()
if leaked:
    sys.exit("a request was sent in plain text: %r" % leaked[0][:200])
