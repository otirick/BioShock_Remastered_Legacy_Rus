"""
Builds the staged assets directory (assets/text, assets/voice, voices.pak, bink_audio.pak)
from a verified localized BioShock Remastered / Legacy Edition installation and a backup
of the original English Maps/*_int.bsm files.
"""
import argparse
import os
import shutil
import struct
import sys

TEXT_SWFS = [
    'ControlsContainer.swf', 'craftingStation.swf', 'craftingStationPC.swf',
    'fonts.swf', 'hacking.swf', 'hackingPC.swf', 'HUDPC.swf', 'maps.swf',
    'pausePC.swf', 'PlasmidEquipStation.swf', 'PlasmiNow.swf', 'PlasmiNowPC.swf',
    'Warning.swf', 'WarningPC.swf',
]

FSB_NAMES = [
    'streams_0_audio.fsb', 'streams_1_audio.fsb', 'streams_2_audio.fsb',
    'streams_3_audio.fsb', 'streams_4_audio.fsb', 'streams_5_audio.fsb',
    'streams_6_audio.fsb', 'streams_7_audio.fsb', 'streams_99_audio.fsb',
    'streams_aivo_audio.fsb',
]

BINK_NAMES = [
    'ATTRACTMOVIE.bik',
    'HARVESTEDGATHERERS.bik',
    'PLANESEQUENCE.bik',
    'PLASMIDBEFRIENDBIGDADDYTRAINING.bik',
    'PLASMIDCRYOSHARDTRAINING.bik',
    'PLASMIDDECOYTRAINING.bik',
    'PLASMIDELECTROBOLTTRAINING.bik',
    'PLASMIDENRAGETRAINING.bik',
    'PLASMIDINCINERATETRAINING.bik',
    'PLASMIDINSECTSWARMTRAINING.bik',
    'PLASMIDSECURITYBEACONTRAINING.bik',
    'PLASMIDSONICBOOMTRAINING.bik',
    'PLASMIDTELEKINESISTRAINING.bik',
    'PLASMIDVORTEXTRAPTRAINING.bik',
    'SAVEDGATHERERS.bik',
    'WOULDYOUKINDLY.bik',
    'WOULDYOUKINDLY4X3.bik',
]


def read_ci(b: bytes, off: int):
    c = b[off]
    off += 1
    neg = c & 0x80
    val = c & 0x3F
    if c & 0x40:
        shift = 6
        while True:
            c2 = b[off]
            off += 1
            val |= (c2 & 0x7F) << shift
            shift += 7
            if not (c2 & 0x80):
                break
    return (-val if neg else val), off


def parse_bsm(path: str):
    b = open(path, 'rb').read()
    _, _, _, _, name_cnt, name_off, exp_cnt, exp_off, _, _ = struct.unpack_from('<IHHIIIIIII', b, 0)
    off = name_off
    names = []
    for _ in range(name_cnt):
        nlen, off = read_ci(b, off)
        s = b[off:off + nlen * 2].decode('utf-16le', errors='replace').rstrip('\x00')
        off += nlen * 2 + 8
        names.append(s)
    off = exp_off
    exps = []
    for i in range(exp_cnt):
        cls, off = read_ci(b, off)
        _, off = read_ci(b, off)
        pkg = struct.unpack_from('<i', b, off)[0]
        off += 8  # pkg + unk0
        name_idx, off = read_ci(b, off)
        name_num = struct.unpack_from('<I', b, off)[0]
        off += 12  # name_num + eflags
        ser_sz, off = read_ci(b, off)
        ser_off = 0
        if ser_sz > 0:
            ser_off, off = read_ci(b, off)
        off += 4  # unk2
        exps.append((i, cls, pkg, names[name_idx], name_num, ser_sz, ser_off))
    return b, names, exps


def extract_mp3(b: bytes, off: int, sz: int) -> bytes:
    d = b[off:off + sz]
    end_bytes = struct.pack('<I', off + sz)
    start = 0
    while True:
        pos = d.find(end_bytes, start, 256)
        if pos < 0:
            raise RuntimeError(f'USound SavedPos not found at 0x{off:x}')
        if pos + 13 <= len(d):
            _, raw_sz = struct.unpack_from('<II', d, pos + 4)
            ci_sz, next_off = read_ci(d, pos + 12)
            if ci_sz == raw_sz and next_off + raw_sz == len(d):
                return d[next_off:]
        start = pos + 1


def main():
    parser = argparse.ArgumentParser(description='Stage BioShock Remastered/Legacy localization assets for Inno Setup.')
    parser.add_argument('--game-dir', required=True, help='Path to localized BioShock Remastered game directory')
    parser.add_argument('--vanilla-maps-dir', required=True, help='Path to backup directory containing clean English *_int.bsm files')
    parser.add_argument('--out-dir', default=os.path.join(os.path.dirname(os.path.abspath(__file__)), 'assets'), help='Output assets directory')
    args = parser.parse_args()

    game = args.game_dir
    bak_maps = args.vanilla_maps_dir
    out_dir = args.out_dir

    text_root = os.path.join(out_dir, 'text', 'ContentBaked', 'pc')
    text_fm = os.path.join(text_root, 'FlashMovies')
    voice_root = os.path.join(out_dir, 'voice')
    voice_sw = os.path.join(voice_root, 'ContentBaked', 'pc', 'Sounds_Windows')

    os.makedirs(text_fm, exist_ok=True)
    os.makedirs(voice_sw, exist_ok=True)

    print('1. Staging Text/UI files...')
    shutil.copy2(os.path.join(game, 'ContentBaked', 'pc', 'Localizedint.lbf'), os.path.join(text_root, 'Localizedint.lbf'))
    for s in TEXT_SWFS:
        shutil.copy2(os.path.join(game, 'ContentBaked', 'pc', 'FlashMovies', s), os.path.join(text_fm, s))
    print(f'   Staged Localizedint.lbf + {len(TEXT_SWFS)} .swf files.')

    print('2. Staging FSB audio banks...')
    for f in FSB_NAMES:
        shutil.copy2(os.path.join(game, 'ContentBaked', 'pc', 'Sounds_Windows', f), os.path.join(voice_sw, f))
    print(f'   Staged {len(FSB_NAMES)} .fsb files.')

    print('3. Building deduplicated voices.pak...')
    cur_maps = os.path.join(game, 'ContentBaked', 'pc', 'Maps')
    key_to_mp3 = {}
    for fn in sorted(os.listdir(bak_maps)):
        if not fn.lower().endswith('_int.bsm'):
            continue
        actual_cur = next((x for x in os.listdir(cur_maps) if x.lower() == fn.lower()), fn)
        cb, _, cexps = parse_bsm(os.path.join(cur_maps, actual_cur))
        bb, _, bexps = parse_bsm(os.path.join(bak_maps, fn))
        exp_names = {e[0] + 1: e[3] for e in cexps}
        for ce, be in zip(cexps, bexps):
            if ce[1] != -2:
                continue
            cmp3 = extract_mp3(cb, ce[6], ce[5])
            bmp3 = extract_mp3(bb, be[6], be[5])
            if cmp3 == bmp3:
                continue
            pkg_name = exp_names.get(ce[2], '').lower()
            snd_name = ce[3].lower()
            key = (pkg_name, snd_name, ce[4])
            if key in key_to_mp3:
                assert key_to_mp3[key] == cmp3, f'Conflict on {key}'
            else:
                key_to_mp3[key] = cmp3

    voices_pak = os.path.join(voice_root, 'voices.pak')
    with open(voices_pak, 'wb') as f:
        f.write(b'BSVP\x01')
        f.write(struct.pack('<I', len(key_to_mp3)))
        for (pkg, snd, nnum), mp3 in sorted(key_to_mp3.items()):
            pb = pkg.encode('utf-8')
            sb = snd.encode('utf-8')
            f.write(struct.pack('<H', len(pb)))
            f.write(pb)
            f.write(struct.pack('<H', len(sb)))
            f.write(sb)
            f.write(struct.pack('<II', nnum, len(mp3)))
            f.write(mp3)
    print(f'   Wrote voices.pak: {len(key_to_mp3)} unique voices ({os.path.getsize(voices_pak) / 1024 / 1024:.2f} MB)')

    print('4. Building bink_audio.pak (track 0 only)...')
    bdir = os.path.join(game, 'ContentBaked', 'pc', 'BinkMovies')
    bdir_files = os.listdir(bdir)
    bink_pak = os.path.join(voice_root, 'bink_audio.pak')
    with open(bink_pak, 'wb') as f:
        f.write(b'BSBK\x01')
        f.write(struct.pack('<I', len(BINK_NAMES)))
        for fn in BINK_NAMES:
            actual_fn = next((x for x in bdir_files if x.lower() == fn.lower()), fn)
            d = open(os.path.join(bdir, actual_fn), 'rb').read()
            magic = d[:4]
            _, nframes, _, _, _, _, _, _, _, naudio = struct.unpack_from('<10I', d, 4)
            hb = 44 if magic[:3] == b'BIK' else 48
            max_in_mem_0 = struct.unpack_from('<I', d, hb)[0]
            sr_0, flags_0 = struct.unpack_from('<HH', d, hb + 4 * naudio)
            ft_off = hb + 12 * naudio
            offs = [struct.unpack_from('<I', d, ft_off + i * 4)[0] & ~1 for i in range(nframes + 1)]
            assert offs[-1] == len(d)
            fnb = actual_fn.encode('utf-8')
            f.write(struct.pack('<H', len(fnb)))
            f.write(fnb)
            f.write(struct.pack('<IIHH', nframes, max_in_mem_0, sr_0, flags_0))
            for i in range(nframes):
                pos = offs[i]
                pkt_sz = struct.unpack_from('<I', d, pos)[0]
                pkt = d[pos + 4:pos + 4 + pkt_sz]
                assert pos + 4 + pkt_sz <= offs[i + 1]
                f.write(struct.pack('<I', pkt_sz))
                f.write(pkt)
    print(f'   Wrote bink_audio.pak: {len(BINK_NAMES)} videos ({os.path.getsize(bink_pak) / 1024 / 1024:.2f} MB)')
    print('DONE!')


if __name__ == '__main__':
    sys.exit(main() or 0)
