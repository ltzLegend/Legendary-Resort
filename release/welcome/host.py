"""Legendary welcome window. Standard-library adapter for the existing Windows launcher.

Only explicit, finite choices from the active prompt cross the loopback bridge.
The original launcher still owns folder dialogs, validation, installation and play.
"""
from pathlib import Path
import builtins
import json
import os
import re
import runpy
import secrets
import subprocess
import sys
import threading
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

HERE = Path(__file__).resolve().parent
PLAYER = HERE.parent / 'resort' / 'play.py'
TYPES = {'.html': 'text/html; charset=utf-8', '.css': 'text/css; charset=utf-8',
         '.js': 'text/javascript; charset=utf-8', '.ico': 'image/x-icon',
         '.jpg': 'image/jpeg', '.wav': 'audio/wav'}
ASSETS = ('index.html', 'welcome.css', 'welcome.js', 'bridge.js',
          'art/legendary.ico',) + tuple(
              'art/' + name + '.jpg' for name in '662 663 666 750 751 755 756 757 759'.split())
CHOICES = {
    '1 or 2 (Enter cancels)': ('source', ('1', '2', '')),
    'Number, S or N (Enter cancels)': ('save', ('s', 'n', '')),
    'S to select, or press Enter to skip.': ('cache', ('s', '')),
    'Choose a number or S. Press Enter to skip.': ('cache', ('s', '')),
    'Copy missing shader and pipeline files? [y/N]': ('confirm', ('y', '')),
}
STEPS = (
    ('FIRST START.', 'source'), ('Choose the folder of Vodka', 'playerFolder'),
    ('Choose the folder of the 41Q', 'oldFolder'), ('Select the original game', 'gameFolder'),
    ('Choose your VODKA data', 'saveFolder'), ('Select your VODKA', 'cacheFolder'),
    ('Taking the files', 'check'), ('Building your own local', 'check'), ('Checking supplied', 'check'),
    ('Setup complete.', 'local'), ('First start: making', 'local'),
    ('Map files made', 'maps'), ('Fixed map files', 'art'), ('Putting our', 'art'),
    ('Corrected surface maps', 'models'), ('New models in this', 'models'),
    ('Plugin ', 'plugins'), ('Sounds of ', 'sounds'), ('Music of ', 'sounds'),
    ('Choose the progress to COPY', 'save'), ('Optional speedup:', 'cache'),
    ('Scanning cache.', 'scan'), ('Cache copied.', 'finish'), ('All matching files', 'finish'),
    ('Skipping the cache copy.', 'finish'), ('Optional cache copy stopped.', 'skipped'),
    ('No shaders were copied', 'skipped'), ('Starting without progress.', 'finish'),
    ('Save copied (', 'finish'), ('Run folder ', 'finish'),
    ('On the first screen HOLD Shift', 'launch'), ('Stopped.', 'error'),
)
def n(s):
    return int(s.replace(',', ''))

class Session:
    def __init__(self):
        self.cv = threading.Condition()
        self.key = secrets.token_urlsafe(32)
        self.revision = 0
        self.step, self.data = 'start', {}
        self.choices, self.space = {}, {}
        self.question = self.answer = None
        self.online = False
        self.detached = False
        self.heartbeat = self.handoff = 0

    def detach(self):
        with self.cv:
            self.detached = True
            self.cv.notify_all()

    def update(self, step, **data):
        with self.cv:
            if self.detached or self.question is not None:
                return
            if self.step == step and self.data == data:
                return
            self.step, self.data = step, data
            self.revision += 1
            if step == 'launch':
                self.handoff = time.monotonic()

    def receive(self, text):
        if self.detached:
            return
        s = text.strip()
        if not s:
            return
        if s.startswith(('Choose the progress to COPY', 'Optional speedup:')):
            self.choices = {}
        found = re.fullmatch(r'(\d{1,2})\s+([A-Za-z]:[\\/].*|\\\\.*)', s)
        if found and self.step in ('save', 'cache'):
            folder = found[2]
            home = str(Path.home())
            if folder.lower().startswith(home.lower() + '\\'):
                folder = '%USERPROFILE%' + folder[len(home):]
            self.choices[found[1]] = folder[:500]
            return
        note = re.fullmatch(r'Save option (\d{1,2}): (.{1,96})', s)
        if note and self.step == 'save' and note[1] in self.choices:
            self.choices[note[1]] = note[2] + '  |  ' + self.choices[note[1]]
            return
        count = re.fullmatch(r'(Copied|World files)\s+([\d,]+) of ([\d,]+)', s)
        if count:
            copying = count[1] == 'Copied'
            self.update('copy' if copying else 'world', done=n(count[2]), total=n(count[3]),
                        **(self.space if copying else {}))
            return
        mats = re.match(r'Materials (\d+) of (\d+)\.', s)
        if mats:
            self.update('materials', current=int(mats[1]), total=int(mats[2]))
            return
        space = re.match(r'([\d,]+) missing files\. Estimated space ([\d.]+) GiB\. Free ([\d.]+) GiB', s)
        if space:
            self.space = dict(space=float(space[2]), free=float(space[3]))
            self.update('confirm', total=n(space[1]), **self.space)
            return
        if re.match(r'Putting [\d,]+ map files', s):
            self.update('maps')
            return
        for prefix, step in STEPS:
            if s.startswith(prefix):
                self.update(step)
                return

    def exchange(self, payload):
        with self.cv:
            if self.detached:
                return {'detached': True}
            cmd = payload.get('cmd')
            if cmd == 'select':
                q = self.question
                if (q is None or self.answer is not None or payload.get('id') != q['id']
                        or payload.get('value') not in q['allowed']):
                    return {'stale': True}
                self.answer = payload['value']
                self.cv.notify_all()
                return {'accepted': True}
            if cmd != 'poll':
                return {'stale': True}
            self.online = True
            self.heartbeat = time.monotonic()
            self.cv.notify_all()
            return dict(seq=self.revision, stage=self.step, data=self.data, question=self.question)

    def ask(self, prompt, text_input):
        spec = CHOICES.get(prompt.strip())
        if not spec or self.detached:
            self.detach()
            return text_input(prompt)
        step, allowed = spec
        folders = self.choices.copy() if step in ('cache','save') else {}
        if prompt.startswith('S to select'):
            folders = {}
        with self.cv:
            self.revision += 1
            if step != self.step:
                self.step, self.data = step, {}
            self.question = dict(id=self.revision, allowed=allowed + tuple(folders), folders=folders)
            self.answer = None
            while self.answer is None and not self.detached:
                if time.monotonic() - self.heartbeat > 9:
                    self.detach()
                    break
                self.cv.wait(.5)
            answer = self.answer
            self.question = self.answer = None
            self.revision += 1
            self.choices = {}
            if answer is not None:
                self.update('check' if step == 'source' else 'working')
                return answer
        print('\nContinue in this window. Use the choices listed above.',flush=True)
        return text_input(prompt)

class Mirror:
    """Pass all writes straight through. Publish only known progress, never console logs."""
    def __init__(self, stream, session):
        self.stream, self.session, self.pending = stream, session, ''
    def __getattr__(self, name):
        return getattr(self.stream, name)
    def write(self, data):
        count = self.stream.write(data)
        if not self.session.detached:
            try:
                lines = re.split(r'[\r\n]', self.pending + data)
                self.pending = lines.pop()[-4096:]
                for line in lines:
                    if line:
                        self.session.receive(line)
            except Exception:
                self.session.detach()
        return count
    def flush(self):
        self.stream.flush()
        if self.pending and not self.session.detached:
            s, self.pending = self.pending, ''
            try:
                self.session.receive(s)
            except Exception:
                self.session.detach()

class LocalWindow(ThreadingHTTPServer):
    allow_reuse_address = False
    daemon_threads = True
    def __init__(self, session):
        self.session = session
        self.assets = {'/'+name: (TYPES[Path(name).suffix], (HERE/name).read_bytes()) for name in ASSETS}
        super().__init__(('127.0.0.1', 0), Handler)
        self.host = '127.0.0.1:' + str(self.server_address[1])
        self.origin = 'http://' + self.host
        self.url = self.origin + '/index.html?host#' + session.key
    def get_request(self):
        sock, addr = super().get_request()
        sock.settimeout(4)
        return sock, addr
    def handle_error(self, request, client_address):
        pass  # A closed tab or an interrupted media read must never stop setup.

class Handler(BaseHTTPRequestHandler):
    def log_message(self,*args):
        pass
    def send(self, status, mime='text/plain', body=b''):
        self.send_response(status)
        self.send_header('Content-Type',mime)
        self.send_header('Content-Length',str(len(body)))
        self.send_header('Cache-Control','no-store')
        self.send_header('Referrer-Policy','no-referrer')
        self.send_header('X-Content-Type-Options','nosniff')
        self.send_header('Cross-Origin-Resource-Policy','same-origin')
        self.send_header('X-Frame-Options','DENY')
        self.send_header('Content-Security-Policy',"default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self'; media-src 'self'; connect-src 'self'; frame-ancestors 'none'; object-src 'none'; base-uri 'none'; form-action 'none'")
        self.end_headers()
        if body:
            self.wfile.write(body)
    def do_GET(self):
        if self.headers.get('Host') != self.server.host:
            return self.send(403)
        name = self.path.partition('?')[0]
        if name == '/art/cadence.wav':
            # Single existing resort track. No user-selected paths or game radio files.
            try:
                source = HERE.parent / 'base/App/package/tools/Sound/Tracks/pulse.wav'
                if source.stat().st_size != 21504044:
                    return self.send(404)
                with source.open('rb') as f:
                    return self.send(200, 'audio/wav', f.read(21504044))
            except OSError:
                return self.send(404)
        item = self.server.assets.get(name)
        if item is None:
            return self.send(404)
        self.send(200,*item)
    def do_POST(self):
        srv = self.server
        if (self.path != '/session' or self.headers.get('Host') != srv.host
            or self.headers.get('Origin') != srv.origin
            or self.headers.get('X-Legendary-Session') != srv.session.key
            or self.headers.get('Content-Type') != 'application/json'
            or 'Transfer-Encoding' in self.headers):
            return self.send(403)
        try:
            length = int(self.headers.get('Content-Length','0'))
            if not 0 < length <= 256:
                return self.send(400)
            message = json.loads(self.rfile.read(length))
            if not isinstance(message,dict):
                return self.send(400)
        except (ValueError, OSError):
            return self.send(400)
        if message.get('cmd') == 'console':
            # Flush the response before waking a blocked console reader.
            try:
                self.send(200,'application/json',b'{"detached":true}')
                self.wfile.flush()
            finally:
                srv.session.detach()
            return
        reply = srv.session.exchange(message)
        self.send(200,'application/json',json.dumps(reply).encode('utf-8'))

def browser_path():
    for path in ('Microsoft/Edge/Application/msedge.exe', 'Google/Chrome/Application/chrome.exe'):
        for key in ('ProgramFiles(x86)', 'ProgramFiles'):
            root = os.environ.get(key,'')
            if root and Path(root).is_absolute() and (Path(root)/path).is_file():
                return Path(root)/path
    return None

def open_window(srv):
    browser = browser_path()
    if not browser:
        raise OSError('No supported browser')
    subprocess.Popen([str(browser), '--app='+srv.url, '--window-size=1280,760'],
                     stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                     close_fds=True)

def watch(srv):
    state = srv.session
    try:
        # Short, bounded lifetime once instructions have passed to the game.
        srv.timeout = .4
        while not state.detached:
            srv.handle_request()
            now = time.monotonic()
            if (state.handoff and now-state.handoff > 55) or (state.online and now-state.heartbeat > 10):
                break
    finally:
        state.detach()
        srv.server_close()
        srv.assets.clear()

def start(session, opener=open_window):
    srv = LocalWindow(session)
    try:
        threading.Thread(target=watch,args=(srv,),daemon=True).start()
        opener(srv)
        with session.cv:
            session.cv.wait_for(lambda: session.online or session.detached,timeout=9)
            if not session.online or session.detached:
                raise OSError('Window did not connect')
    except BaseException:
        session.detach()
        raise

def run(session, script):
    old_input, out = builtins.input, sys.stdout
    tee = Mirror(out, session)
    def ask(prompt=''):
        tee.flush()
        if not session.detached and prompt.strip() in CHOICES:
            print('\nChoose in the Legendary window. Close that window to continue here.',file=out,flush=True)
        return session.ask(prompt, old_input)
    try:
        if session.online and not session.detached:
            sys.stdout, builtins.input = tee, ask
        runpy.run_path(str(script),run_name='__main__')
    finally:
        builtins.input, sys.stdout = old_input, out
        err = sys.exc_info()[1]
        failed = err is not None and not (isinstance(err,SystemExit) and err.code in (0,77,None))
        if not session.detached and session.online:
            session.update('error' if failed else 'ended')
            with session.cv:
                session.cv.wait_for(lambda: session.detached,timeout=4 if failed else 1)
        session.detach()

def main():
    session = Session()
    if sys.stdin is not None and sys.stdin.isatty() and sys.stdout.isatty():
        print('Opening Legendary. Keep this window open during setup and play.',flush=True)
        try:
            start(session)
        except Exception:
            session.detach()
            print('Continuing in text mode.',flush=True)
    else:
        session.detach()
    # Exactly one invocation. A launcher failure must never replay setup.
    run(session,PLAYER)

if __name__ == '__main__':
    main()
