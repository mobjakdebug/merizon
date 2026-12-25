"""Stage the native source as a separate Horizon WebAssembly project."""
import hashlib
from pathlib import Path
import shutil
import subprocess
import sys
import tomllib
import zipfile


MOD = Path(__file__).resolve().parents[1] / 'mod'
OUT = MOD / 'target' / 'horizon-mod'


def build(tool):
    stage = MOD / 'target' / 'wasm-project'
    stage.mkdir(parents=True, exist_ok=True)
    # Keep the compiler cache between builds, but never ship stale sources or assets.
    for folder in ('src', 'assets'):
        target = stage / folder
        if target.exists():
            shutil.rmtree(target)
        shutil.copytree(MOD / folder, target)
    manifest = (MOD / 'horizon-mod.toml').read_text()
    pin = tomllib.loads(manifest)['native']['horizon']
    cargo = (MOD / 'Cargo.toml').read_text()
    (stage / 'Cargo.toml').write_text(cargo + f'\n[package.metadata.horizon]\nsdk = "{pin}"\n')
    (stage / 'horizon-mod.toml').write_text(manifest.split('[native]', 1)[0].rstrip() + '\n')
    (stage / 'mod.wasm').unlink(missing_ok=True)
    if (MOD / 'Cargo.lock').is_file():
        shutil.copyfile(MOD / 'Cargo.lock', stage / 'Cargo.lock')
    sdk = MOD / '.horizon' / 'sdk'
    if sdk.is_dir():
        sdk_copy = stage / '.horizon' / 'sdk'
        if sdk_copy.exists():
            shutil.rmtree(sdk_copy)
        shutil.copytree(sdk, sdk_copy)
    package = stage / 'target' / 'horizon-mod' / 'merizon.hmod'
    package.unlink(missing_ok=True)
    subprocess.run([tool, 'build', '--wasm'], cwd=stage, check=True)
    with zipfile.ZipFile(package) as archive:
        metadata = tomllib.loads(archive.read('horizon-mod.toml').decode())
        wasm = archive.read('mod.wasm')
        if ('native' in metadata or metadata['id'] != 'merizon' or metadata['side'] != 'client'
                or not wasm.startswith(b'\0asm') or not 8 < len(wasm) <= 64 * 1024**2
                or hashlib.sha512(wasm).hexdigest() != metadata['wasm']['sha512']
                or not metadata['wasm']['toolchain'] or archive.testzip() is not None):
            raise ValueError('Invalid Merizon WebAssembly package')
    OUT.mkdir(parents=True, exist_ok=True)
    result = OUT / 'merizon-wasm.hmod'
    shutil.copyfile(package, result)
    print(result, hashlib.sha256(result.read_bytes()).hexdigest())


if __name__ == '__main__':
    build(str(Path(sys.argv[1]).resolve()) if len(sys.argv) > 1 else 'cargo-horizon-mod')
