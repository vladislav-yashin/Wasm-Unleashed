import gzip
from http.client import HTTPConnection
from pathlib import Path
import socket
import socketserver
import subprocess
import sys
import tempfile
import threading
import time
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import serve


class FakeRelay(socketserver.BaseRequestHandler):
    """One WebSocket upgrade or HTTP `/online` reply, enough to prove the proxy is transparent."""
    def handle(self):
        head = b''
        while b'\r\n\r\n' not in head:
            chunk = self.request.recv(4096)
            if not chunk:
                return
            head += chunk
        header_block, rest = head.split(b'\r\n\r\n', 1)
        lines = header_block.decode('latin-1').split('\r\n')
        method, target, _ = lines[0].split(' ', 2)
        if target == '/online':
            length = 0
            origin = ''
            for line in lines[1:]:
                if ':' not in line:
                    continue
                key, value = line.split(':', 1)
                if key.lower() == 'content-length':
                    length = int(value.strip())
                elif key.lower() == 'origin':
                    origin = value.strip()
            while len(rest) < length:
                chunk = self.request.recv(4096)
                if not chunk:
                    break
                rest += chunk
            body_text = rest[:length].decode('utf-8', 'replace')
            count = 1 if (method == 'POST' and body_text.startswith('active ') and origin) else 0
            payload = f'{{"online":{count}}}\n'.encode()
            self.request.sendall(
                b'HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nCache-Control: no-store\r\n'
                + f'Content-Length: {len(payload)}\r\nConnection: close\r\n\r\n'.encode()
                + payload
            )
            return
        self.request.sendall(b'HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\n\r\n')
        while True:
            data = self.request.recv(4096)
            if not data:
                return
            self.request.sendall(data)


class ServeTests(unittest.TestCase):
    def test_object_encoding_negotiation(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / 'objects').mkdir()
            data = b'game asset' * 1000
            (root / 'objects/hash').write_bytes(data)
            (root / 'objects/hash.gz').write_bytes(gzip.compress(data, mtime=0))
            process = subprocess.Popen([
                sys.executable, str(Path(__file__).with_name('serve.py')),
                '--port', '0', '--data', str(root), '--dist', str(root),
            ], stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
            try:
                url = process.stdout.readline().strip().split()[-1]
                port = int(url.rsplit(':', 1)[1])
                for encoding, compressed in [('gzip', True), ('br, gzip;q=1', True),
                                              ('gzip;q=0', False), ('identity', False)]:
                    connection = HTTPConnection('127.0.0.1', port, timeout=5)
                    try:
                        connection.request('GET', '/data/objects/hash', headers={'Accept-Encoding': encoding})
                        response = connection.getresponse()
                        self.assertEqual(response.status, 200)
                        self.assertEqual(response.getheader('Vary'), 'Accept-Encoding')
                        self.assertEqual(response.getheader('Content-Encoding'), 'gzip' if compressed else None)
                        body = response.read()
                        self.assertEqual(gzip.decompress(body) if compressed else body, data)
                    finally:
                        connection.close()
            finally:
                process.terminate()
                process.wait(timeout=5)
                process.stdout.close()

    def test_relay_proxy_forwards_the_upgrade_and_the_tunnel(self):
        upstream = socketserver.ThreadingTCPServer(('127.0.0.1', 0), FakeRelay)
        upstream.daemon_threads = True
        relay_port = upstream.server_address[1]
        thread = threading.Thread(target=upstream.serve_forever, daemon=True)
        thread.start()
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            process = subprocess.Popen([
                sys.executable, str(Path(__file__).with_name('serve.py')),
                '--port', '0', '--data', str(root), '--dist', str(root),
                '--relay-port', str(relay_port),
            ], stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
            try:
                url = process.stdout.readline().strip().split()[-1]
                port = int(url.rsplit(':', 1)[1])
                with socket.create_connection(('127.0.0.1', port), timeout=5) as client:
                    client.sendall((
                        'GET /relay?target=127.0.0.1:9442 HTTP/1.1\r\n'
                        f'Host: 127.0.0.1:{port}\r\n'
                        f'Origin: http://127.0.0.1:{port}\r\n'
                        'Upgrade: websocket\r\n'
                        'Connection: Upgrade\r\n'
                        'Sec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\n'
                        'Sec-WebSocket-Version: 13\r\n\r\n'
                    ).encode())
                    head = b''
                    while b'\r\n\r\n' not in head:
                        chunk = client.recv(4096)
                        self.assertTrue(chunk, 'the proxy closed the handshake')
                        head += chunk
                    self.assertIn(b' 101 ', head.split(b'\r\n', 1)[0])
                    client.sendall(b'game frame')
                    echoed = b''
                    while len(echoed) < len(b'game frame'):
                        echoed += client.recv(4096)
                    self.assertEqual(echoed, b'game frame')
            finally:
                process.terminate()
                process.wait(timeout=5)
                process.stdout.close()
        upstream.shutdown()
        upstream.server_close()

    def test_online_proxy_forwards_get_and_post_and_503_without_relay(self):
        upstream = socketserver.ThreadingTCPServer(('127.0.0.1', 0), FakeRelay)
        upstream.daemon_threads = True
        relay_port = upstream.server_address[1]
        thread = threading.Thread(target=upstream.serve_forever, daemon=True)
        thread.start()
        try:
            with tempfile.TemporaryDirectory() as directory:
                root = Path(directory)
                process = subprocess.Popen([
                    sys.executable, str(Path(__file__).with_name('serve.py')),
                    '--port', '0', '--data', str(root), '--dist', str(root),
                    '--relay-port', str(relay_port),
                ], stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
                try:
                    url = process.stdout.readline().strip().split()[-1]
                    port = int(url.rsplit(':', 1)[1])
                    connection = HTTPConnection('127.0.0.1', port, timeout=5)
                    try:
                        connection.request('GET', '/online')
                        response = connection.getresponse()
                        self.assertEqual(response.status, 200)
                        self.assertEqual(response.getheader('Cache-Control'), 'no-store')
                        self.assertEqual(response.read().strip(), b'{"online":0}')

                        payload = b'active 0123456789abcdef0123456789abcdef'
                        connection.request('POST', '/online', body=payload, headers={
                            'Origin': f'http://127.0.0.1:{port}',
                            'Content-Type': 'text/plain;charset=UTF-8',
                        })
                        response = connection.getresponse()
                        self.assertEqual(response.status, 200)
                        self.assertEqual(response.read().strip(), b'{"online":1}')
                    finally:
                        connection.close()
                finally:
                    process.terminate()
                    process.wait(timeout=5)
                    process.stdout.close()

                # Without --relay / --relay-port, /online returns 503 cleanly.
                static_proc = subprocess.Popen([
                    sys.executable, str(Path(__file__).with_name('serve.py')),
                    '--port', '0', '--data', str(root), '--dist', str(root),
                ], stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
                try:
                    url = static_proc.stdout.readline().strip().split()[-1]
                    port = int(url.rsplit(':', 1)[1])
                    connection = HTTPConnection('127.0.0.1', port, timeout=5)
                    try:
                        connection.request('GET', '/online')
                        response = connection.getresponse()
                        response.read()
                        self.assertEqual(response.status, 503)
                    finally:
                        connection.close()
                finally:
                    static_proc.terminate()
                    static_proc.wait(timeout=5)
                    static_proc.stdout.close()
        finally:
            upstream.shutdown()
            upstream.server_close()

    def test_relay_origins_follow_the_bind(self):
        self.assertEqual(serve.allowed_origins('127.0.0.1', 8080),
                         'http://127.0.0.1:8080,http://localhost:8080')
        self.assertEqual(serve.allowed_origins('0.0.0.0', 8080), '')
        self.assertIn('http://192.168.1.5:8080', serve.allowed_origins('192.168.1.5', 8080))


if __name__ == '__main__':
    unittest.main()
