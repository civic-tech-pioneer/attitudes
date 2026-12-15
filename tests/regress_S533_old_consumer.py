"""S533 AC3 / F-WRK-4: a consumer built against the 3-case role-failure still links (TECHNICAL 7)."""
from pathlib import Path
import tempfile

import role_mock as rm

OLD = 'variant role-failure { refused, unavailable, failed }'
NEW = 'variant role-failure { refused, unavailable, failed, claim-held, session-limit }'


def main():
    with tempfile.TemporaryDirectory(prefix='s533-old-') as directory:
        tmp = Path(directory)
        old = tmp / 'old-aggregate'
        rm.copy_mod(rm.ROLE, old)
        # The fixture as rating and ranking ship it today: the 0.2.0 WIT copy before S533.
        wit = old / 'wit/deps/attitudes/attitudes.wit'
        wit.write_text(wit.read_text().replace(NEW, OLD))
        lib = old / 'logic/src/lib.rs'
        lib.write_text('\n'.join(line for line in lib.read_text().splitlines()
                                 if 'ClaimHeld' not in line and 'SessionLimit' not in line) + '\n')
        rm.ROLE = old
        preview = None
        try:
            preview = rm.setup_preview(tmp)  # raises on host.refused: provider export type mismatch
            assert rm.mcp(preview, 'ping') is True
        finally:
            if preview is not None:
                rm.command('watane-dev', 'serve', '--stop', '--dir', str(tmp / 'aggregate'))
    print('regress_S533_old_consumer: a 3-case role-turn consumer links')


if __name__ == '__main__':
    main()
