# ==========================================================================
# KELORIN / Difficult https clients
#
# File     : tests/data/tls/visitors.py
# Purpose  : Check the server with another TLS client, while silent, broken, and
#            disconnecting clients are present, and watch its memory.
# Contract : Arguments are the directory of PEM files, the port of service.kn,
#            its time limit in milliseconds, the process to watch, the number
#            of connections, the seconds a prompt answer may take, and the
#            number of clients at the same time. The last request stops the
#            service. Any failure ends with an error status.
#
# © Orbis Elite, Inc.
# ==========================================================================

import os
import socket
import ssl
import struct
import subprocess
import sys
import threading
import time

FILES = sys.argv[1]
PORT, LIMIT, SERVER, VISITS = map(int, sys.argv[2:6])
PROMPT = float(sys.argv[6])
CROWD = int(sys.argv[7])
HELLO = b"GET /hello HTTP/1.1\r\nHost: localhost\r\n\r\n"
passed = 0


def done(text):
    global passed
    passed += 1
    print("PASS: https " + text, flush=True)


def connect():
    end = time.monotonic() + 30
    while True:
        try:
            return socket.create_connection(("127.0.0.1", PORT), 60)
        except ConnectionRefusedError:
            if time.monotonic() > end:
                raise
            time.sleep(0.05)


def trusting(version=None):
    context = ssl.create_default_context(cafile=os.path.join(FILES, "root.pem"))
    if version is not None:
        context.minimum_version = context.maximum_version = version
    return context


CLIENT = trusting()


def secure(context=CLIENT):
    peer = connect()
    try:
        # A missing close message raises an error instead of an ordinary end.
        return context.wrap_socket(peer, server_hostname="localhost", suppress_ragged_eofs=False)
    except BaseException:
        peer.close()
        raise


def receive_all(channel):
    parts = []
    while True:
        part = channel.recv(65536)
        if not part:
            return b"".join(parts)
        parts.append(part)


def ask(data, context=CLIENT):
    with secure(context) as channel:
        channel.sendall(data)
        return receive_all(channel)


def body_of(answer):
    head, _, body = answer.partition(b"\r\n\r\n")
    assert head.startswith(b"HTTP/1.1 200 "), answer[:200]
    return body


def receive_plain(peer):
    parts = []
    try:
        while True:
            part = peer.recv(65536)
            if not part:
                break
            parts.append(part)
    except ConnectionResetError:
        pass
    return b"".join(parts)


def first_message():
    """The first message of a client, without sending it."""
    channel = CLIENT.wrap_bio(ssl.MemoryBIO(), output := ssl.MemoryBIO(), server_hostname="localhost")
    try:
        channel.do_handshake()
    except ssl.SSLWantReadError:
        return output.read()


def together(count, work):
    problems = []

    def one(index):
        try:
            work(index)
        except BaseException as problem:
            problems.append(repr(problem))

    threads = [threading.Thread(target=one, args=(index,)) for index in range(count)]
    for thread in threads:
        thread.start()
    for thread in threads:
        thread.join()
    assert not problems, problems[:3]


last = b"GET /hello HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n"
for version in (ssl.TLSVersion.TLSv1_2, ssl.TLSVersion.TLSv1_3):
    assert body_of(ask(last, trusting(version))) == b"hello"
done("answers another client with both protocol versions")

opening = first_message()


def disconnect(index):
    peer = connect()
    if index % 3:
        peer.sendall(opening[: 20 + index * 7])
    if index % 2:
        peer.setsockopt(socket.SOL_SOCKET, socket.SO_LINGER, struct.pack("ii", 1, 0))
    peer.close()


def usage():
    # Connections that ended a moment ago may still be closing.
    time.sleep(0.3)
    memory = subprocess.run(["ps", "-o", "rss=", "-p", str(SERVER)], stdout=subprocess.PIPE, check=True)
    folder = "/proc/%d/fd" % SERVER
    if os.path.isdir(folder):
        count = len(os.listdir(folder))
    else:
        listing = subprocess.run(["lsof", "-a", "-p", str(SERVER), "-d", "0-65535"], stdout=subprocess.PIPE)
        count = listing.stdout.count(b"\n")
    return int(memory.stdout), count


def visit(count):
    def many(index):
        for turn in range(count // 10):
            if turn % 5 == 4:
                disconnect(turn % 40)
            else:
                assert body_of(ask(last)) == b"hello"

    together(10, many)


visit(VISITS // 3)
before = usage()
visit(VISITS)
after = usage()
assert after[1] == before[1], (before, after)
# Larger requests come later, because their memory would hide a small leak.
assert after[0] - before[0] < 1500, (before, after)
done("%d more connections add %d KiB and no descriptor" % (VISITS, after[0] - before[0]))

try:
    secure(ssl.create_default_context()).close()
    raise SystemExit("the test authority is trusted by the host")
except ssl.SSLCertVerificationError:
    done("a client that refuses the certificate is no problem")

# In stress mode every byte that is not text costs a collection.
for data in (bytes(range(256)) * (12000 if VISITS >= 1000 else 40), b"text" * 500000):
    head = b"POST /echo HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\nContent-Length: %d\r\n\r\n" % len(data)
    assert body_of(ask(head + data)) == data
done("large bodies in both directions")

with secure() as channel:
    channel.sendall(HELLO * 3)
    assert receive_all(channel).count(b"\r\n\r\nhello") == 3
done("several requests on one connection")

for request in (HELLO, b"\x16\x03\x01\xff\xff", b"\x00" * 100, b"\r\n\r\n"):
    with connect() as peer:
        peer.sendall(request)
        assert b"HTTP" not in receive_plain(peer)
done("no answer to plain text and to garbage")

# Keep silent clients and clients in the middle of a handshake around.
start = time.monotonic()
silent = [connect() for _ in range(40)]
for index, peer in enumerate(silent):
    if index % 4 == 1:
        peer.sendall(opening[:50])
    elif index % 4 == 2:
        peer.sendall(opening)
quiet = [secure() for _ in range(5)]
slowest = 0
while time.monotonic() - start < LIMIT / 2000:
    began = time.monotonic()
    assert body_of(ask(last)) == b"hello"
    slowest = max(slowest, time.monotonic() - began)
assert slowest < PROMPT, slowest
for peer in silent:
    receive_plain(peer)
    peer.close()
for channel in quiet:
    assert receive_all(channel) == b""
    channel.close()
waited = time.monotonic() - start
assert LIMIT / 1000 * 0.9 < waited < LIMIT / 1000 * 2 + 5, waited
done("silent clients delay nobody and are closed in time")


together(60, disconnect)
for _ in range(10):
    channel = secure()
    channel.sendall(b"POST /echo HTTP/1.1\r\nHost: localhost\r\nContent-Length: 900000\r\n\r\nx")
    channel.close()
assert body_of(ask(last)) == b"hello"
done("disconnecting clients end only their own connection")

together(CROWD, lambda index: body_of(ask(last)) == b"hello" or sys.exit(1))
done("%d clients at the same time" % CROWD)


ask(b"GET /stop HTTP/1.1\r\nHost: localhost\r\n\r\n")
print("PASS: https service (%d checks)" % passed)
