use std::collections::HashMap;
use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

fn read_u16_le(b: &[u8], off: usize) -> Result<u16, String> {
    if off + 2 > b.len() {
        return Err(format!("EOF reading u16 at 0x{:x}", off));
    }
    Ok(u16::from_le_bytes([b[off], b[off + 1]]))
}

fn read_u32_le(b: &[u8], off: usize) -> Result<u32, String> {
    if off + 4 > b.len() {
        return Err(format!("EOF reading u32 at 0x{:x}", off));
    }
    Ok(u32::from_le_bytes([b[off], b[off + 1], b[off + 2], b[off + 3]]))
}

fn read_i32_le(b: &[u8], off: usize) -> Result<i32, String> {
    Ok(read_u32_le(b, off)? as i32)
}

fn read_u64_le(b: &[u8], off: usize) -> Result<u64, String> {
    if off + 8 > b.len() {
        return Err(format!("EOF reading u64 at 0x{:x}", off));
    }
    Ok(u64::from_le_bytes([
        b[off], b[off + 1], b[off + 2], b[off + 3],
        b[off + 4], b[off + 5], b[off + 6], b[off + 7],
    ]))
}

fn read_ci(b: &[u8], mut off: usize) -> Result<(i32, usize), String> {
    if off >= b.len() {
        return Err(format!("EOF reading compact index at 0x{:x}", off));
    }
    let c = b[off];
    off += 1;
    let neg = (c & 0x80) != 0;
    let mut val: i32 = (c & 0x3f) as i32;
    if (c & 0x40) != 0 {
        let mut shift = 6;
        loop {
            if off >= b.len() {
                return Err(format!("EOF inside compact index at 0x{:x}", off));
            }
            let c2 = b[off];
            off += 1;
            val |= ((c2 & 0x7f) as i32) << shift;
            shift += 7;
            if (c2 & 0x80) == 0 {
                break;
            }
            if shift > 31 {
                return Err("Compact index overflow".into());
            }
        }
    }
    Ok((if neg { -val } else { val }, off))
}

fn encode_ci(val: i32) -> Vec<u8> {
    let neg = val < 0;
    let mut v: u32 = val.unsigned_abs();
    let mut out = Vec::with_capacity(5);
    let mut b0 = (v & 0x3f) as u8;
    v >>= 6;
    if neg {
        b0 |= 0x80;
    }
    if v != 0 {
        b0 |= 0x40;
    }
    out.push(b0);
    while v != 0 {
        let mut b = (v & 0x7f) as u8;
        v >>= 7;
        if v != 0 {
            b |= 0x80;
        }
        out.push(b);
    }
    out
}

#[derive(Clone)]
struct BsmExport {
    index: usize,
    cls: i32,
    sup: i32,
    pkg: i32,
    unk0: u32,
    name_idx: i32,
    name_num: u32,
    eflags: u64,
    ser_sz: i32,
    ser_off: i32,
    unk2: u32,
}

struct BsmPackage {
    name_off: usize,
    imp_off: usize,
    exp_off: usize,
    names: Vec<String>,
    exports: Vec<BsmExport>,
}

fn parse_bsm(b: &[u8]) -> Result<BsmPackage, String> {
    if b.len() < 0x40 {
        return Err("File too small to be a UE package".into());
    }
    let tag = read_u32_le(b, 0)?;
    if tag != 0x9e2a83c1 {
        return Err(format!("Invalid UE package tag: 0x{:08x}", tag));
    }
    let name_cnt = read_u32_le(b, 12)? as usize;
    let name_off = read_u32_le(b, 16)? as usize;
    let exp_cnt = read_u32_le(b, 20)? as usize;
    let exp_off = read_u32_le(b, 24)? as usize;
    let imp_off = read_u32_le(b, 32)? as usize;

    let mut off = name_off;
    let mut names = Vec::with_capacity(name_cnt);
    for _ in 0..name_cnt {
        let (nlen, next_off) = read_ci(b, off)?;
        off = next_off;
        if nlen < 0 {
            return Err(format!("Negative name length {}", nlen));
        }
        let byte_len = (nlen as usize) * 2;
        if off + byte_len + 8 > b.len() {
            return Err("Name table out of bounds".into());
        }
        let mut units = Vec::with_capacity(nlen as usize);
        for j in 0..(nlen as usize) {
            units.push(read_u16_le(b, off + j * 2)?);
        }
        while units.last() == Some(&0) {
            units.pop();
        }
        let s = String::from_utf16_lossy(&units);
        off += byte_len + 8;
        names.push(s);
    }
    if off != imp_off {
        return Err(format!(
            "Name table end 0x{:x} != imp_off 0x{:x}",
            off, imp_off
        ));
    }

    off = exp_off;
    let mut exports = Vec::with_capacity(exp_cnt);
    for i in 0..exp_cnt {
        let (cls, o1) = read_ci(b, off)?;
        let (sup, o2) = read_ci(b, o1)?;
        let pkg = read_i32_le(b, o2)?;
        let unk0 = read_u32_le(b, o2 + 4)?;
        let (name_idx, o3) = read_ci(b, o2 + 8)?;
        let name_num = read_u32_le(b, o3)?;
        let eflags = read_u64_le(b, o3 + 4)?;
        let (ser_sz, o4) = read_ci(b, o3 + 12)?;
        let (ser_off, o5) = if ser_sz > 0 {
            read_ci(b, o4)?
        } else {
            (0, o4)
        };
        let unk2 = read_u32_le(b, o5)?;
        off = o5 + 4;
        if (name_idx as usize) >= names.len() {
            return Err(format!("Export {} invalid name_idx {}", i, name_idx));
        }
        exports.push(BsmExport {
            index: i,
            cls,
            sup,
            pkg,
            unk0,
            name_idx,
            name_num,
            eflags,
            ser_sz,
            ser_off,
            unk2,
        });
    }
    if off != b.len() {
        return Err(format!(
            "Export table end 0x{:x} != file len 0x{:x}",
            off,
            b.len()
        ));
    }

    Ok(BsmPackage {
        name_off,
        imp_off,
        exp_off,
        names,
        exports,
    })
}

/// Dynamically locates the USound LazyArray header inside an export body,
/// supporting 18-byte (Legacy Edition), 28-byte (2016 Remastered), or any other prefix length.
fn locate_usound_split(bd: &[u8], ser_off: usize, ser_sz: usize) -> Option<(usize, u32, usize)> {
    let end_bytes = ((ser_off + ser_sz) as u32).to_le_bytes();
    let max_scan = bd.len().min(256);
    let mut start = 0;
    while start + 4 <= max_scan {
        if let Some(rel) = bd[start..max_scan]
            .windows(4)
            .position(|w| w == end_bytes)
        {
            let pos = start + rel;
            if pos + 13 <= bd.len() {
                if let (Ok(z), Ok(raw_sz), Ok((ci_sz, next_off))) = (
                    read_u32_le(bd, pos + 4),
                    read_u32_le(bd, pos + 8),
                    read_ci(bd, pos + 12),
                ) {
                    if ci_sz >= 0
                        && (ci_sz as u32) == raw_sz
                        && next_off + (raw_sz as usize) == bd.len()
                    {
                        return Some((pos, z, next_off));
                    }
                }
            }
            start = pos + 1;
        } else {
            break;
        }
    }
    None
}

fn load_voices_pak(path: &Path) -> Result<HashMap<(String, String, u32), Vec<u8>>, String> {
    let d = fs::read(path).map_err(|e| format!("Failed reading {}: {}", path.display(), e))?;
    if d.len() < 9 || &d[0..5] != b"BSVP\x01" {
        return Err("Invalid voices.pak header".into());
    }
    let count = read_u32_le(&d, 5)? as usize;
    let mut off = 9;
    let mut map = HashMap::with_capacity(count);
    for _ in 0..count {
        let plen = read_u16_le(&d, off)? as usize;
        off += 2;
        let pkg = std::str::from_utf8(&d[off..off + plen])
            .map_err(|e| e.to_string())?
            .to_string();
        off += plen;

        let slen = read_u16_le(&d, off)? as usize;
        off += 2;
        let snd = std::str::from_utf8(&d[off..off + slen])
            .map_err(|e| e.to_string())?
            .to_string();
        off += slen;

        let nnum = read_u32_le(&d, off)?;
        let mlen = read_u32_le(&d, off + 4)? as usize;
        off += 8;
        if off + mlen > d.len() {
            return Err("Truncated voices.pak".into());
        }
        let mp3 = d[off..off + mlen].to_vec();
        off += mlen;
        map.insert((pkg, snd, nnum), mp3);
    }
    Ok(map)
}

fn atomic_write(path: &Path, data: &[u8]) -> Result<(), String> {
    let mut tmp = path.as_os_str().to_os_string();
    tmp.push(".rus_tmp");
    let tmp_path = PathBuf::from(tmp);
    {
        let mut f =
            fs::File::create(&tmp_path).map_err(|e| format!("Create {}: {}", tmp_path.display(), e))?;
        f.write_all(data)
            .map_err(|e| format!("Write {}: {}", tmp_path.display(), e))?;
        f.sync_all()
            .map_err(|e| format!("Sync {}: {}", tmp_path.display(), e))?;
    }
    // On Windows fs::rename fails if target exists; remove or replace cleanly.
    if path.exists() {
        let mut old = path.as_os_str().to_os_string();
        old.push(".rus_old");
        let old_path = PathBuf::from(old);
        let _ = fs::remove_file(&old_path);
        fs::rename(path, &old_path)
            .map_err(|e| format!("Backup rename {}: {}", path.display(), e))?;
        if let Err(e) = fs::rename(&tmp_path, path) {
            let _ = fs::rename(&old_path, path);
            return Err(format!("Replace rename {}: {}", path.display(), e));
        }
        let _ = fs::remove_file(&old_path);
    } else {
        fs::rename(&tmp_path, path)
            .map_err(|e| format!("Rename {}: {}", path.display(), e))?;
    }
    Ok(())
}

fn patch_one_bsm(
    bsm_path: &Path,
    voices: &HashMap<(String, String, u32), Vec<u8>>,
    backup_dir: Option<&Path>,
) -> Result<(usize, usize), String> {
    let orig = fs::read(bsm_path).map_err(|e| format!("Read {}: {}", bsm_path.display(), e))?;
    let pkg = parse_bsm(&orig)?;

    // Build 1-based export index -> lowercase name map for Package lookup
    let mut exp_names: HashMap<i32, String> = HashMap::with_capacity(pkg.exports.len());
    for e in &pkg.exports {
        exp_names.insert(
            (e.index + 1) as i32,
            pkg.names[e.name_idx as usize].to_lowercase(),
        );
    }

    // Verify exports are contiguous starting at 0x40 up to name_off
    let mut cur_check = 0x40usize;
    for e in &pkg.exports {
        if e.ser_sz > 0 {
            if (e.ser_off as usize) != cur_check {
                return Err(format!(
                    "Non-contiguous export {} in {} (0x{:x} != 0x{:x})",
                    e.index,
                    bsm_path.display(),
                    e.ser_off,
                    cur_check
                ));
            }
            cur_check += e.ser_sz as usize;
        }
    }
    if cur_check != pkg.name_off {
        return Err(format!(
            "Exports end 0x{:x} != name_off 0x{:x}",
            cur_check, pkg.name_off
        ));
    }

    let mut out = Vec::with_capacity(orig.len() + orig.len() / 2);
    out.extend_from_slice(&orig[0..0x40]);

    let mut new_exports = Vec::with_capacity(pkg.exports.len());
    let mut replaced_count = 0usize;
    let mut total_sounds = 0usize;

    for e in &pkg.exports {
        let mut ne = e.clone();
        let new_off = out.len();
        let old_off = e.ser_off as usize;
        let old_sz = e.ser_sz as usize;
        let bd = &orig[old_off..old_off + old_sz];

        if e.cls != -2 || old_sz == 0 {
            out.extend_from_slice(bd);
            ne.ser_off = if old_sz > 0 { new_off as i32 } else { 0 };
            ne.ser_sz = old_sz as i32;
        } else {
            total_sounds += 1;
            let (vpos, z, mp3_off) = locate_usound_split(bd, old_off, old_sz).ok_or_else(|| {
                format!(
                    "Failed locating USound SavedPos for export {} ({}) in {}",
                    e.index,
                    pkg.names[e.name_idx as usize],
                    bsm_path.display()
                )
            })?;

            let pkg_name = exp_names.get(&e.pkg).cloned().unwrap_or_default();
            let snd_name = pkg.names[e.name_idx as usize].to_lowercase();
            let mp3: &[u8] = if let Some(rus) = voices.get(&(pkg_name, snd_name, e.name_num)) {
                replaced_count += 1;
                rus.as_slice()
            } else {
                &bd[mp3_off..]
            };

            let prefix = &bd[..vpos];
            let ci_len = encode_ci(mp3.len() as i32);
            let new_sz = prefix.len() + 12 + ci_len.len() + mp3.len();
            let new_end = new_off + new_sz;

            out.extend_from_slice(prefix);
            out.extend_from_slice(&(new_end as u32).to_le_bytes());
            out.extend_from_slice(&z.to_le_bytes());
            out.extend_from_slice(&(mp3.len() as u32).to_le_bytes());
            out.extend_from_slice(&ci_len);
            out.extend_from_slice(mp3);

            ne.ser_off = new_off as i32;
            ne.ser_sz = new_sz as i32;
        }
        new_exports.push(ne);
    }

    let new_name_off = out.len();
    let new_imp_off = new_name_off + (pkg.imp_off - pkg.name_off);
    out.extend_from_slice(&orig[pkg.name_off..pkg.exp_off]);

    let new_exp_off = out.len();
    for ne in &new_exports {
        out.extend_from_slice(&encode_ci(ne.cls));
        out.extend_from_slice(&encode_ci(ne.sup));
        out.extend_from_slice(&ne.pkg.to_le_bytes());
        out.extend_from_slice(&ne.unk0.to_le_bytes());
        out.extend_from_slice(&encode_ci(ne.name_idx));
        out.extend_from_slice(&ne.name_num.to_le_bytes());
        out.extend_from_slice(&ne.eflags.to_le_bytes());
        out.extend_from_slice(&encode_ci(ne.ser_sz));
        if ne.ser_sz > 0 {
            out.extend_from_slice(&encode_ci(ne.ser_off));
        }
        out.extend_from_slice(&ne.unk2.to_le_bytes());
    }

    // Update UE package header offsets
    out[16..20].copy_from_slice(&(new_name_off as u32).to_le_bytes());
    out[24..28].copy_from_slice(&(new_exp_off as u32).to_le_bytes());
    out[32..36].copy_from_slice(&(new_imp_off as u32).to_le_bytes());

    // Full round-trip validation before writing a single byte to disk!
    let vpkg = parse_bsm(&out)?;
    for ve in &vpkg.exports {
        if ve.cls == -2 && ve.ser_sz > 0 {
            let vo = ve.ser_off as usize;
            let vs = ve.ser_sz as usize;
            if locate_usound_split(&out[vo..vo + vs], vo, vs).is_none() {
                return Err(format!(
                    "Post-build validation failed on export {} in {}",
                    ve.index,
                    bsm_path.display()
                ));
            }
        }
    }

    if replaced_count == 0 {
        return Ok((0, total_sounds));
    }

    if let Some(bdir) = backup_dir {
        fs::create_dir_all(bdir).map_err(|e| format!("Mkdir {}: {}", bdir.display(), e))?;
        let dst = bdir.join(bsm_path.file_name().unwrap());
        if !dst.exists() {
            fs::copy(bsm_path, &dst).map_err(|e| format!("Backup {}: {}", dst.display(), e))?;
        }
    }

    atomic_write(bsm_path, &out)?;
    Ok((replaced_count, total_sounds))
}

fn cmd_patch_bsm(maps_dir: &Path, pak_path: &Path, backup_dir: Option<&Path>) -> Result<(), String> {
    println!("Loading voice pack {}...", pak_path.display());
    let voices = load_voices_pak(pak_path)?;
    println!("Loaded {} unique Russian voice entries.", voices.len());

    let mut files: Vec<PathBuf> = fs::read_dir(maps_dir)
        .map_err(|e| format!("ReadDir {}: {}", maps_dir.display(), e))?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| {
            p.is_file()
                && p.file_name()
                    .and_then(|n| n.to_str())
                    .map(|s| s.to_lowercase().ends_with("_int.bsm"))
                    .unwrap_or(false)
        })
        .collect();
    files.sort();

    if files.is_empty() {
        return Err(format!("No *_int.bsm files found in {}", maps_dir.display()));
    }

    let mut grand_replaced = 0usize;
    let mut grand_sounds = 0usize;
    for p in &files {
        let (rep, tot) = patch_one_bsm(p, &voices, backup_dir)?;
        grand_replaced += rep;
        grand_sounds += tot;
        println!(
            "  OK {:32} ({:4}/{:4} voices patched)",
            p.file_name().unwrap().to_string_lossy(),
            rep,
            tot
        );
    }
    println!(
        "Done patching {} maps: {}/{} voice lines replaced and verified.",
        files.len(),
        grand_replaced,
        grand_sounds
    );
    Ok(())
}

fn cmd_patch_bink(bink_dir: &Path, pak_path: &Path, backup_dir: Option<&Path>) -> Result<(), String> {
    println!("Loading Bink audio pack {}...", pak_path.display());
    let pak = fs::read(pak_path).map_err(|e| format!("Read {}: {}", pak_path.display(), e))?;
    if pak.len() < 9 || &pak[0..5] != b"BSBK\x01" {
        return Err("Invalid bink_audio.pak header".into());
    }
    let count = read_u32_le(&pak, 5)? as usize;

    // Map lowercase filename -> actual path in bink_dir
    let mut dir_map: HashMap<String, PathBuf> = HashMap::new();
    for entry in fs::read_dir(bink_dir)
        .map_err(|e| format!("ReadDir {}: {}", bink_dir.display(), e))?
    {
        if let Ok(e) = entry {
            let p = e.path();
            if p.is_file() {
                if let Some(name) = p.file_name().and_then(|n| n.to_str()) {
                    dir_map.insert(name.to_lowercase(), p);
                }
            }
        }
    }

    let mut off = 9usize;
    let mut patched = 0usize;

    for _ in 0..count {
        let fn_len = read_u16_le(&pak, off)? as usize;
        off += 2;
        let fname = std::str::from_utf8(&pak[off..off + fn_len])
            .map_err(|e| e.to_string())?
            .to_string();
        off += fn_len;

        let nframes = read_u32_le(&pak, off)? as usize;
        let max_in_mem_0 = read_u32_le(&pak, off + 4)?;
        let sr_0 = read_u16_le(&pak, off + 8)?;
        let flags_0 = read_u16_le(&pak, off + 10)?;
        off += 12;

        let mut packets: Vec<&[u8]> = Vec::with_capacity(nframes);
        for _ in 0..nframes {
            let psz = read_u32_le(&pak, off)? as usize;
            off += 4;
            if off + psz > pak.len() {
                return Err("Truncated bink_audio.pak".into());
            }
            packets.push(&pak[off..off + psz]);
            off += psz;
        }

        let target = match dir_map.get(&fname.to_lowercase()) {
            Some(p) => p,
            None => {
                println!("  SKIP {} (not found in game)", fname);
                continue;
            }
        };

        let orig = fs::read(target).map_err(|e| format!("Read {}: {}", target.display(), e))?;
        if orig.len() < 52 {
            return Err(format!("{} too small", fname));
        }
        let magic = &orig[0..4];
        let orig_nframes = read_u32_le(&orig, 8)? as usize;
        let naudio = read_u32_le(&orig, 40)? as usize;
        let hb: usize = if &magic[0..3] == b"BIK" {
            44
        } else if &magic[0..3] == b"KB2" {
            48
        } else {
            return Err(format!("{}: unsupported Bink magic {:?}", fname, magic));
        };

        if orig_nframes != nframes || naudio < 1 {
            println!(
                "  SKIP {} (frame/track mismatch: game={}x{}, pak={})",
                fname, orig_nframes, naudio, nframes
            );
            continue;
        }

        let ft_off = hb + 12 * naudio;
        let data_start = ft_off + (nframes + 1) * 4;
        if data_start > orig.len() {
            return Err(format!("{}: invalid frame table", fname));
        }

        let mut orig_offs = Vec::with_capacity(nframes + 1);
        let mut keyframes = Vec::with_capacity(nframes + 1);
        for i in 0..=nframes {
            let raw = read_u32_le(&orig, ft_off + i * 4)?;
            keyframes.push(raw & 1);
            orig_offs.push((raw & !1) as usize);
        }
        if orig_offs[0] != data_start || orig_offs[nframes] != orig.len() {
            return Err(format!("{}: frame table bounds mismatch", fname));
        }

        let mut out = Vec::with_capacity(orig.len() + 1024 * 1024);
        out.extend_from_slice(&orig[0..data_start]);

        // Patch track[0] audio metadata in header
        out[hb..hb + 4].copy_from_slice(&max_in_mem_0.to_le_bytes());
        let sr_off = hb + 4 * naudio;
        out[sr_off..sr_off + 2].copy_from_slice(&sr_0.to_le_bytes());
        out[sr_off + 2..sr_off + 4].copy_from_slice(&flags_0.to_le_bytes());

        let mut new_offs = Vec::with_capacity(nframes + 1);
        let mut largest_frame = 0usize;

        for i in 0..nframes {
            let f_start = out.len();
            new_offs.push((f_start as u32) | keyframes[i]);

            let orig_pos = orig_offs[i];
            let orig_end = orig_offs[i + 1];
            let old_t0_sz = read_u32_le(&orig, orig_pos)? as usize;
            let rest_start = orig_pos + 4 + old_t0_sz;
            if rest_start > orig_end {
                return Err(format!("{}: frame {} track 0 overflow", fname, i));
            }

            // Write new Russian track[0] packet
            let pkt = packets[i];
            out.extend_from_slice(&(pkt.len() as u32).to_le_bytes());
            out.extend_from_slice(pkt);
            // Copy remaining audio tracks (1..naudio-1) + untouched video packet!
            out.extend_from_slice(&orig[rest_start..orig_end]);

            let flen = out.len() - f_start;
            if flen > largest_frame {
                largest_frame = flen;
            }
        }
        new_offs.push((out.len() as u32) | keyframes[nframes]);

        // Write updated file_size, largest_frame_size, and frame offset table
        let new_file_sz = (out.len() - 8) as u32;
        out[4..8].copy_from_slice(&new_file_sz.to_le_bytes());
        out[12..16].copy_from_slice(&(largest_frame as u32).to_le_bytes());
        for i in 0..=nframes {
            out[ft_off + i * 4..ft_off + i * 4 + 4].copy_from_slice(&new_offs[i].to_le_bytes());
        }

        if let Some(bdir) = backup_dir {
            fs::create_dir_all(bdir).map_err(|e| format!("Mkdir {}: {}", bdir.display(), e))?;
            let dst = bdir.join(target.file_name().unwrap());
            if !dst.exists() {
                fs::copy(target, &dst).map_err(|e| format!("Backup {}: {}", dst.display(), e))?;
            }
        }

        atomic_write(target, &out)?;
        patched += 1;
        println!("  OK {:40} ({} frames, track 0 patched)", fname, nframes);
    }

    println!("Done patching {} Bink videos.", patched);
    Ok(())
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 4 {
        eprintln!("Usage:");
        eprintln!("  bioshock_rus_patcher patch-bsm  <maps_dir> <voices.pak> [backup_dir]");
        eprintln!("  bioshock_rus_patcher patch-bink <bink_dir> <bink_audio.pak> [backup_dir]");
        std::process::exit(2);
    }
    let backup = args.get(4).map(|s| Path::new(s.as_str()));
    let res = match args[1].as_str() {
        "patch-bsm" => cmd_patch_bsm(Path::new(&args[2]), Path::new(&args[3]), backup),
        "patch-bink" => cmd_patch_bink(Path::new(&args[2]), Path::new(&args[3]), backup),
        other => Err(format!("Unknown command: {}", other)),
    };
    if let Err(e) = res {
        let _ = io::stderr().write_all(format!("ERROR: {}\n", e).as_bytes());
        std::process::exit(1);
    }
}
