# ==========================================================================
# KELORIN / Difficult HTTP clients
#
# File     : tests/data/http-tasks/clients.py
# Purpose  : Stay silent, send slowly, stop reading, and disconnect while
#            other clients must keep receiving prompt answers.
# Contract : Arguments are the port of service.kn, its time limit in
#            milliseconds, and the seconds a prompt answer may take. Any failure
#            ends with an error status; the last request stops the service.
#
# © Orbis Elite, Inc.
# ==========================================================================

import socket
import struct
import sys
import threading
import time

PORT = int(sys.argv[1])
LIMIT = int(sys.argv[2]) / 1000
PROMPT = float(sys.argv[3])
HELLO = b"GET /hello HTTP/1.1\r\nHost: x\r\n\r\n"


def in_time(passed):
    return LIMIT * 0.9 < passed < LIMIT + 2.4


def connect():
    end = time.monotonic() + 20
    while True:
        try:
            return socket.create_connection(("127.0.0.1", PORT), 20)
        except ConnectionRefusedError:
            if time.monotonic() > end:
                raise
            time.sleep(0.05)


def receive_all(peer):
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


def ask(data):
    with connect() as peer:
        peer.sendall(data)
        peer.shutdown(socket.SHUT_WR)
        return receive_all(peer)


def get(path):
    return ask(b"GET " + path + b" HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n")


def elapsed(action):
    start = time.monotonic()
    value = action()
    return value, time.monotonic() - start


def together(actions):
    failures = []

    def run(action):
        try:
            action()
        except BaseException as problem:
            failures.append(problem)

    threads = [threading.Thread(target=run, args=(action,)) for action in actions]
    for thread in threads:
        thread.start()
    for thread in threads:
        thread.join()
    if failures:
        raise failures[0]


def silent():
    with connect() as peer:
        reply, passed = elapsed(lambda: receive_all(peer))
    assert reply == b"" and in_time(passed), (reply, passed)


def trickle(start, piece):
    with connect() as peer:
        begin = time.monotonic()
        peer.sendall(start)
        peer.settimeout(0.05)
        reply = b""
        while time.monotonic() - begin < LIMIT + 5:
            try:
                peer.sendall(piece)
                part = peer.recv(65536)
                if not part:
                    break
                reply += part
            except socket.timeout:
                continue
            except (ConnectionResetError, BrokenPipeError):
                break
        passed = time.monotonic() - begin
    # A reset can overtake the response when more bytes were on their way.
    assert reply == b"" or reply.startswith(b"HTTP/1.1 408 "), reply
    assert in_time(passed), passed


def halted(start):
    with connect() as peer:
        peer.sendall(start)
        reply, passed = elapsed(lambda: receive_all(peer))
    assert reply.startswith(b"HTTP/1.1 408 ") and in_time(passed), (reply, passed)


def stops_reading():
    with connect() as peer:
        peer.sendall(b"GET /large HTTP/1.1\r\nHost: x\r\n\r\n")
        time.sleep(LIMIT + 1)
        assert len(receive_all(peer)) < 16777216


def leaves(data):
    peer = connect()
    peer.sendall(data)
    peer.setsockopt(socket.SOL_SOCKET, socket.SO_LINGER, struct.pack("ii", 1, 0))
    peer.close()


def prompt_requests():
    slowest = 0
    for _ in range(100):
        reply, passed = elapsed(lambda: get(b"/hello"))
        assert reply.endswith(b"\r\n\r\nhello"), reply
        slowest = max(slowest, passed)
    assert slowest < PROMPT, slowest


def read_reply(peer, buffer):
    while b"\r\n\r\nhello" not in buffer:
        part = peer.recv(4096)
        assert part, buffer
        buffer += part
    head, _, rest = buffer.partition(b"\r\n\r\nhello")
    return head, rest


get(b"/hello")
post = b"POST /length HTTP/1.1\r\nHost: x\r\nContent-Length: 50\r\n\r\nabc"
difficult = [silent] * 6 + [stops_reading] * 2
difficult += [lambda: trickle(b"GET /hello HTTP/1.1\r\nX: ", b"a")] * 3
difficult += [lambda: halted(post)] * 3
difficult += [lambda: halted(b"GET /hel")] * 2
together(difficult + [prompt_requests])
print("PASS: silent, slow, and unread connections do not delay others")

for data in (b"", b"GET /he", post, HELLO, b"GET /large HTTP/1.1\r\nHost: x\r\n\r\n", b"GET /slow HTTP/1.1\r\nHost: x\r\n\r\n"):
    for _ in range(10):
        leaves(data)
assert get(b"/hello").endswith(b"hello")
print("PASS: disconnecting clients do no harm")

_, passed = elapsed(lambda: together([lambda: get(b"/slow")] * 15))
assert 0.3 <= passed < 1.1 + PROMPT, passed
print("PASS: waiting handlers run side by side")

idle = [connect() for _ in range(20)]
time.sleep(0.1)
reply, passed = elapsed(lambda: get(b"/hello"))
assert reply.endswith(b"hello") and LIMIT * 0.5 < passed < LIMIT + 2.4, (reply, passed)
for peer in idle:
    peer.close()
print("PASS: connections above the maximum wait for a free place")

with connect() as peer:
    rest = b""
    for turn in range(3):
        peer.sendall(HELLO)
        head, rest = read_reply(peer, rest)
        assert (b"Connection: close" in head) == (turn == 2), head
    assert receive_all(peer) == b""
with connect() as peer:
    peer.sendall(HELLO * 3)
    assert receive_all(peer).count(b"\r\n\r\nhello") == 3
assert b"Connection: close" in ask(b"GET /hello HTTP/1.0\r\n\r\n")
print("PASS: persistent connections end after the allowed requests")

with connect() as peer:
    assert get(b"/stop").endswith(b"bye")
    assert receive_all(peer) == b""
