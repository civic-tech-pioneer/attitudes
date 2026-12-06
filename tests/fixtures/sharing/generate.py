"""Independent sharing goldens for design/TECHNICAL.md 8.2 and 8.4."""
from pathlib import Path
from struct import pack
from subprocess import run
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey

OUT = Path(__file__).parent
ALPHABET = 'ybndrfg8ejkmcpqxot1uwisza345h769'
SEEDS = {
    'bob': bytes.fromhex('9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60'),
    'alice': bytes.fromhex('4ccd089b28ff96da9db6c346ec114e0f5b8a319f35aba624da8cf6ed4fb8a6fb'),
    'cleo': bytes.fromhex('c5aa8df43f9f837bedb7442f31dcb7b166d38535076f094b85ce3a2e0b4458f7'),
    'stranger': bytes.fromhex('f5e5767cf153319517630f226876b86c8160cc583bc013744c6bf255f5cc0ee5'),
}

def z32(raw):
    bits = int.from_bytes(raw, 'big') << 4
    return ''.join(ALPHABET[(bits >> (255 - index * 5)) & 31] for index in range(52))

KEYS = {name: z32(Ed25519PrivateKey.from_private_bytes(seed).public_key().public_bytes_raw()) for name, seed in SEEDS.items()}
SPACE = f"shared:{KEYS['alice']}.00112233445566778899aabbccddeeff"
SUBJECT = f"local/rating#rating.item:{KEYS['alice']}.1"

def string(value):
    encoded = value.encode('utf-8')
    return pack('>H', len(encoded)) + encoded

def blob(value):
    return pack('>H', len(value)) + value

def batch(author, seq, roster=None, subjects=(), attitudes=(), space=SPACE, signer=None, asker='local/attitudes'):
    payload = b'\x01' + string(space) + string(KEYS[author]) + pack('>Q', seq)
    if roster is None:
        payload += b'\x00'
    else:
        title, keys = roster
        payload += b'\x01' + string(title) + pack('>H', len(keys)) + b''.join(map(string, keys))
    payload += pack('>H', len(subjects))
    for id_, kind, title, body, refs, cap in subjects:
        payload += string(id_) + string(kind) + string(title) + string(body) + pack('>H', len(refs)) + b''.join(map(string, refs)) + string(cap)
    payload += pack('>H', len(attitudes))
    for voice, subject, kind, value, basis, cap, source in attitudes:
        payload += string(voice) + string(subject) + string(kind) + blob(value) + bytes([basis]) + string(cap) + string(source)
    purpose = 'attitudes/space-batch/1'
    message = b'watane/mod-sign/1\x00' + string(asker) + string(purpose) + pack('>I', len(payload)) + payload
    signature = Ed25519PrivateKey.from_private_bytes(SEEDS[signer or author]).sign(message)
    file = b'attitudes-batch/1\x0a' + string(asker) + signature + pack('>I', len(payload)) + payload
    return payload, signature, file

CONVENER = batch('alice', 1, ('Q1 backlog', sorted([KEYS['bob'], KEYS['cleo']])),
    [(SUBJECT, 'local/rating#rating.item', 'Ship weekly', '', [], 'local/rating')])
CONVENER_EMPTY = batch('alice', 1, ('Q1 backlog', sorted([KEYS['bob'], KEYS['cleo']])))
MEMBER = batch('bob', 1, attitudes=[('self', SUBJECT, 'local/rating#rating.score', b'\x07', 0, 'local/rating', '')])
MEMBER_MISSING = batch('bob', 1, attitudes=[('self', f"local/rating#rating.item:{KEYS['cleo']}.1", 'local/rating#rating.score', b'\x07', 0, 'local/rating', '')])
MEMBER2 = batch('bob', 2, attitudes=[('self', SUBJECT, 'local/rating#rating.score', b'\x08', 0, 'local/rating', '')])
OTHER_SPACE = batch('bob', 1, attitudes=[('self', SUBJECT, 'local/rating#rating.score', b'\x07', 0, 'local/rating', '')], space=SPACE[:-1] + '0')
AS_CLEO = batch('cleo', 1, attitudes=[('self', SUBJECT, 'local/rating#rating.score', b'\x07', 0, 'local/rating', '')], signer='bob')
EQUIVOCAL = batch('bob', 1, attitudes=[('self', SUBJECT, 'local/rating#rating.score', b'\x08', 0, 'local/rating', '')])
OTHER_ASKER = batch('bob', 1, attitudes=[('self', SUBJECT, 'local/rating#rating.score', b'\x07', 0, 'local/rating', '')], asker='local/other')
STRANGER = batch('stranger', 1, attitudes=[('self', SUBJECT, 'local/rating#rating.score', b'\x07', 0, 'local/rating', '')])
NONCANONICAL = batch('bob', 1, attitudes=[('self', SUBJECT, 'local/rating#rating.z', b'\x01', 0, 'local/rating', ''), ('self', SUBJECT, 'local/rating#rating.a', b'\x01', 0, 'local/rating', '')])
CONVENER2 = batch('alice', 2, ('Q1 backlog', sorted([KEYS['bob'], KEYS['cleo'], KEYS['stranger']])), [(SUBJECT, 'local/rating#rating.item', 'Ship weekly', '', [], 'local/rating')])
CONVENER2_SHRUNK = batch('alice', 2, ('Q1 backlog', sorted([KEYS['bob'], KEYS['stranger']])), [(SUBJECT, 'local/rating#rating.item', 'Ship weekly', '', [], 'local/rating')])
VALUE_OFFSET = MEMBER[0].index(b'\x00\x01\x07\x00') + 2
FLIPPED_PAYLOAD = MEMBER[0][:VALUE_OFFSET] + bytes([MEMBER[0][VALUE_OFFSET] ^ 1]) + MEMBER[0][VALUE_OFFSET + 1:]
FLIPPED = (FLIPPED_PAYLOAD, MEMBER[1], MEMBER[2][:-len(MEMBER[0])] + FLIPPED_PAYLOAD)
CONVENER_FORGED = batch('alice', 1, ('Q1 backlog', sorted([KEYS['bob'], KEYS['cleo']])),
    [(SUBJECT, 'local/rating#rating.item', 'Ship weekly', '', [], 'local/rating')], signer='stranger')
TITLE_OFFSET = CONVENER[0].index(b'Q1 backlog')
CONVENER_FLIPPED_PAYLOAD = CONVENER[0][:TITLE_OFFSET] + b'Q2' + CONVENER[0][TITLE_OFFSET + 2:]
CONVENER_FLIPPED = (CONVENER_FLIPPED_PAYLOAD, CONVENER[1], CONVENER[2][:-len(CONVENER[0])] + CONVENER_FLIPPED_PAYLOAD)
if __name__ == '__main__':
    # Watane P17 log 4.4: independent cross-project signing-domain check.
    p17_message = b'watane/mod-sign/1\x00' + string('local/signer-holder') + string('attitudes/vote') + pack('>I', 3) + b'yes'
    assert p17_message.hex() == '776174616e652f6d6f642d7369676e2f310000136c6f63616c2f7369676e65722d686f6c646572000e6174746974756465732f766f746500000003796573'
    assert Ed25519PrivateKey.from_private_bytes(SEEDS['bob']).sign(p17_message).hex() == 'b353eb5916f8cfff29fa0c8035106194995fa34ede47f94cbbc829b1c05fbb75916c2fe1a5a5f7d79bb5bb32c122c7ef078bd88b2a0533fdfe130c142bd08c00'
    assert KEYS['bob'] == '47pjoycnsrfmxikm95jh13y88e8qnhzu5kungjpxyepgt7a8krpy'
    assert KEYS['alice'] == '8iybxo9eeqriirizbkuw4g56z1qjomgxf5njpdgy3ik9nkzwcagy'
    cases = [('convener-1', CONVENER), ('convener-empty', CONVENER_EMPTY), ('convener-2', CONVENER2), ('convener-2-shrunk', CONVENER2_SHRUNK), ('member-1', MEMBER), ('member-missing', MEMBER_MISSING), ('member-2', MEMBER2), ('member-1-flipped', FLIPPED), ('member-1-other-space', OTHER_SPACE), ('member-1-as-cleo', AS_CLEO), ('member-1-equivocal', EQUIVOCAL), ('member-1-asker', OTHER_ASKER), ('stranger-1', STRANGER), ('member-1-noncanonical', NONCANONICAL), ('convener-1-flipped', CONVENER_FLIPPED), ('convener-1-forged', CONVENER_FORGED)]
    rust = ['//! Independent signed golden bytes for design/TECHNICAL.md 8.2 and 8.4 (generated by tests/fixtures/sharing/generate.py).', '']
    for name, (payload, signature, file) in cases:
        (OUT / f'{name}.batch').write_bytes(file)
        symbol = name.upper().replace('-', '_')
        rust.append(f'pub const {symbol}: &[u8; {len(file)}] = &[\n    ' + ', '.join(str(byte) for byte in file) + ',\n];\n')
        print(name, len(payload), len(file), signature.hex())
    golden_path = OUT.parents[2] / 'logic/src/sharing/goldens.rs'
    golden_path.write_text('\n'.join(rust))
    run(['rustfmt', '--edition', '2024', str(golden_path)], check=True)
