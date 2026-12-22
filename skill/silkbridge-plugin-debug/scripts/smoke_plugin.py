"""Exercise current plugin APIs against a temporary local service, never desktop data."""
import argparse
import json
import os
from pathlib import Path
import socket
import subprocess
import tempfile
import threading
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from urllib.parse import parse_qs, urlparse
from urllib.request import Request, build_opener, ProxyHandler


class MockSSO(BaseHTTPRequestHandler):
    def log_message(self, *_):
        pass

    def do_POST(self):
        url = urlparse(self.path)
        query = parse_qs(url.query)
        if url.path == '/session':
            code = self.headers.get('sso_app', '') + ':' + query.get('userId', [''])[0]
            body = {'sessionCode': code}
        elif url.path == '/token':
            body = {'token': 'mock-token:' + query.get('sessionCode', [''])[0]}
        else:
            self.send_error(404)
            return
        encoded = json.dumps(body).encode()
        self.send_response(200)
        self.send_header('Content-Type', 'application/json')
        self.send_header('Content-Length', str(len(encoded)))
        self.end_headers()
        self.wfile.write(encoded)


def read_object(path):
    value = json.loads(Path(path).read_text(encoding='utf-8-sig')) if path else {}
    if not isinstance(value, dict):
        raise ValueError('Parameter and input files must contain JSON objects')
    return value


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--repo', type=Path, default=Path.cwd())
    parser.add_argument('--plugin', type=Path)
    parser.add_argument('--params', type=Path)
    parser.add_argument('--input', type=Path)
    args = parser.parse_args()
    repo = args.repo.resolve()
    if not (repo / 'local/Cargo.toml').is_file():
        raise ValueError('--repo must point to SilkBridge')
    hidden = subprocess.CREATE_NO_WINDOW if os.name == 'nt' else 0
    subprocess.run(['cargo', 'build', '--manifest-path', str(repo / 'local/Cargo.toml'), '--locked', '--offline', '--bin', 'swagger-local-workbench'], check=True, creationflags=hidden)
    executable = repo / 'local/target/debug' / ('swagger-local-workbench.exe' if os.name == 'nt' else 'swagger-local-workbench')
    # Proxy-free client is restricted to the ephemeral loopback service.
    opener = build_opener(ProxyHandler({}))
    mock = ThreadingHTTPServer(('127.0.0.1', 0), MockSSO)
    thread = threading.Thread(target=mock.serve_forever, daemon=True)
    thread.start()
    mock_url = f'http://127.0.0.1:{mock.server_port}'
    with socket.socket() as port_socket:
        port_socket.bind(('127.0.0.1', 0))
        port = port_socket.getsockname()[1]
    base = f'http://127.0.0.1:{port}'

    def api(method, path, data=None):
        request = Request(base + '/api/v1' + path, data=None if data is None else json.dumps(data).encode(), method=method, headers={'Content-Type': 'application/json'})
        with opener.open(request, timeout=40) as response:
            raw = response.read()
            return json.loads(raw) if raw else None

    profiles = []
    project_id = None
    process = None
    try:
        with tempfile.TemporaryDirectory(prefix='silkbridge-plugin-test-') as temporary:
            env = os.environ.copy()
            env['WORKBENCH_DATABASE_URL'] = 'sqlite://' + str(Path(temporary) / 'test.sqlite').replace('\\', '/')
            env['WORKBENCH_BIND'] = f'127.0.0.1:{port}'
            with open(Path(temporary) / 'service.log', 'wb') as log:
                process = subprocess.Popen([str(executable)], env=env, stdout=log, stderr=log, creationflags=hidden)
                try:
                    ready = False
                    for _ in range(150):
                        if process.poll() is not None:
                            raise RuntimeError('Isolated service exited before becoming ready')
                        try:
                            with opener.open(base + '/health', timeout=.5) as response:
                                ready = json.load(response).get('status') == 'ok'
                            if ready:
                                break
                        except (OSError, ValueError):
                            time.sleep(.1)
                    if not ready:
                        raise RuntimeError('Isolated service did not start within 15 seconds')
                    script = (args.plugin or repo / 'local/plugins/sso-two-step.js').read_text(encoding='utf-8-sig')
                    manifest = api('POST', '/tools/plugins', {'script': script})['manifest']
                    params = read_object(args.params)
                    input_value = read_object(args.input)
                    if not args.plugin:
                        params = {'sessionUrl': mock_url + '/session', 'tokenUrl': mock_url + '/token', 'appId': 'mock-app-a', **params}
                        input_value = {'account': 'mock-user', **input_value}
                    profile = api('POST', '/tools/profiles', {'pluginId': manifest['id'], 'name': 'isolated-smoke-a', 'params': params})
                    profiles.append(profile['id'])
                    result = api('POST', f"/tools/profiles/{profile['id']}/run", {'input': input_value})
                    assert isinstance(result.get('result'), dict), 'Expected a result object'
                    if not args.plugin and not args.params and not args.input:
                        assert result['result']['token'] == 'mock-token:mock-app-a:mock-user'
                        second = api('POST', '/tools/profiles', {'pluginId': manifest['id'], 'name': 'isolated-smoke-b', 'params': {**params, 'appId': 'mock-app-b'}})
                        profiles.append(second['id'])
                        second_result = api('POST', f"/tools/profiles/{second['id']}/run", {'input': input_value})
                        assert second_result['result']['token'] == 'mock-token:mock-app-b:mock-user'
                        updated_script = script.replace("version: '" + manifest['version'] + "'", "version: 'smoke-hot-update'")
                        updated = api('POST', '/tools/plugins', {'script': updated_script})
                        assert updated['manifest']['version'] == 'smoke-hot-update'
                        assert api('POST', f"/tools/profiles/{profile['id']}/run", {'input': input_value}) == result
                    project = api('POST', '/projects', {'name': 'isolated-plugin-smoke'})
                    project_id = project['id']
                    if not args.plugin and isinstance(result['result'].get('token'), str):
                        for profile_id in profiles:
                            expected = api('POST', f'/tools/profiles/{profile_id}/run', {'input': input_value})
                            token = api('POST', f'/projects/{project_id}/authenticator/token', {'profileId': profile_id, 'input': input_value})
                            assert token['token'] == expected['result']['token']
                        assert api('GET', f'/projects/{project_id}/sources') == [], 'Role authentication should not require an environment'
                    assertion = {'left': '${nodes.tool.result}', 'operator': 'not_null'} if args.plugin else {'left': '${nodes.tool.result}', 'operator': 'eq', 'right': result['result']}
                    flow = api('POST', f'/projects/{project_id}/flows', {'name': 'result-reference', 'definition': {'version': 1, 'nodes': [
                        {'id': 'tool', 'type': 'TOOL', 'config': {'profileId': profile['id'], 'input': input_value}},
                        {'id': 'assert', 'type': 'ASSERT', 'config': assertion}
                    ]}})
                    run = api('POST', f"/projects/{project_id}/flows/{flow['id']}/runs", {'input': {}})
                    assert run['run']['status'] == 'PASSED', 'TOOL to ASSERT reference failed'
                    print(json.dumps({'status': 'passed', 'pluginId': manifest['id'], 'profilesTested': len(profiles), 'resultPaths': ['result.' + key for key in result['result']], 'flowReference': 'passed', 'database': 'isolated temporary'}, ensure_ascii=False))
                finally:
                    # Remove only this runner's project and profiles, including its OS secret references.
                    try:
                        if process.poll() is None:
                            if project_id is not None:
                                api('DELETE', f'/projects/{project_id}')
                            for profile_id in profiles:
                                api('DELETE', f'/tools/profiles/{profile_id}')
                    finally:
                        process.terminate()
                        process.wait(timeout=10)
    finally:
        if process is not None and process.poll() is None:
            process.kill()
            process.wait(timeout=10)
        mock.shutdown()
        mock.server_close()


if __name__ == '__main__':
    main()
