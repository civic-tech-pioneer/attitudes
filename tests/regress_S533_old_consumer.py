"""S533 AC3 / F-WRK-4: a consumer built against the 3-case role-failure still links (TECHNICAL 7)."""
from pathlib import Path
import tempfile

import role_mock as rm

def remove_once(text: str, fragment: str) -> str:
    assert text.count(fragment) == 1, f'expected exactly one: {fragment}'
    return text.replace(fragment, '')


def remove_function(text: str, signature: str) -> str:
    assert text.count(signature) == 1, f'expected exactly one: {signature}'
    start = text.index(signature)
    opening = text.index('{', start)
    depth = 1
    end = opening + 1
    while depth:
        depth += (text[end] == '{') - (text[end] == '}')
        end += 1
    return text[:start] + text[end:]


def main():
    with tempfile.TemporaryDirectory(prefix='s533-old-') as directory:
        tmp = Path(directory)
        old = tmp / 'old-aggregate'
        rm.copy_mod(rm.ROLE, old)
        # The fixture as rating and ranking ship it today: the 0.2.0 WIT copy before S533.
        wit = old / 'wit/deps/attitudes/attitudes.wit'
        old_wit = wit.read_text()
        assert old_wit.count('variant role-failure { refused, unavailable, failed }') == 1
        assert old_wit.count('  role-turn: async func(space: string, name: string, item: string, ttl: u64) -> result<string, role-failure>;\n') == 1
        old_wit = remove_once(old_wit, '  variant role-failure-detailed { refused, unavailable, failed, claim-held, session-limit }\n')
        old_wit = remove_once(old_wit, '  role-turn-detailed: async func(space: string, name: string, item: string, ttl: u64) -> result<string, role-failure-detailed>;\n')
        wit.write_text(old_wit)
        world = old / 'wit/world.wit'
        old_world = remove_once(world.read_text(), '  role-turn-detailed: async func(space: string, item: string) -> string;\n')
        world.write_text(remove_once(old_world, '  role-cap-held: async func(space: string) -> string;\n'))
        lib = old / 'logic/src/lib.rs'
        old_lib = lib.read_text()
        assert old_lib.count('host_api::RoleFailureDetailed::Failed => "failed",') == 1
        old_lib = remove_function(old_lib, '    pub async fn role_turn_detailed(')
        old_lib = remove_function(old_lib, '    async fn role_turn_detailed(')
        old_lib = remove_function(old_lib, '    async fn role_cap_held(')
        assert 'role_turn_detailed' not in old_lib and 'RoleFailureDetailed' not in old_lib
        lib.write_text(old_lib)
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
