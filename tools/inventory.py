"""Regenerate the port checklist from Meteor's module constructors and registry."""
import re
import subprocess
import sys
from pathlib import Path

PORT_STATUS = {
    'auto-jump': 'implemented (Jump mode; LowHop is unavailable)',
    'auto-walk': 'partial (simple direction; Smart/Baritone unavailable)',
    'auto-clicker': 'partial (screen behavior/lifecycle simplified)',
    'fast-use': 'partial (all items; selected-item mode unavailable)',
    'rotation': 'implemented',
    'sprint': 'partial (movement input and vanilla eligibility)',
    'time-changer': 'partial (client sky presentation only)',
    'timer': 'partial (client tick clock only)',
    'weather-changer': 'partial (client sky presentation only)',
    'zoom': 'implemented',
}


def inventory(repo):
    root = repo / 'src/main/java/meteordevelopment/meteorclient/systems/modules'
    source = (root / 'Modules.java').read_text()
    classes = {path.stem: path for path in root.rglob('*.java') if 'extends Module' in path.read_text()}
    seen = set()
    for cls in re.findall(r'^\s*add\(new (\w+)\(\)\);', source, re.M):
        path = classes[cls]
        text = path.read_text()
        match = re.search(r'super\s*\(Categories\.(\w+),\s*"([^"]+)"', text)
        if not match:
            raise ValueError(path)
        category, name = match.groups()
        if name in seen:
            raise ValueError(f'Duplicate registration: {name}')
        seen.add(name)
        settings = re.findall(r'\.name\("([^"]+)"\)', text)
        yield category, name, path.relative_to(repo), settings


def main(repo):
    rev = subprocess.check_output(['git', '-C', repo, 'rev-parse', 'HEAD'], text=True).strip()
    rows = list(inventory(repo))
    print('# Meteor registry\n')
    print(f'{len(rows)} registrations at `{rev}` including the two optional Baritone modules.')
    print('Names below are literal `.name(...)` calls in the registered source files;')
    print('settings constructed dynamically or by helpers may differ. See PORTING.md for actual support.\n')
    previous = None
    for category, name, path, settings in rows:
        if category != previous:
            print(f'\n## {category} ({sum(c == category for c, *_ in rows)})\n')
            previous = category
        link = f'https://github.com/MeteorDevelopment/meteor-client/blob/{rev}/{path}'
        detail = ': ' + ', '.join(settings) if settings else ''
        status = PORT_STATUS.get(name, 'not implemented')
        print(f'- [{name}]({link}) — **{status}**' + detail)


if __name__ == '__main__':
    main(Path(sys.argv[1]))
