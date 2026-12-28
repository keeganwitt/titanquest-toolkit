# Titan Quest Anniversary Edition — Save & Archive Binary Formats

## 1. `database.arz` (ARZ v3)

- **Header (24 bytes):** `u32 magic (0x00030004)`, `u32 record_table_offset`, `u32 record_table_size`, `u32 record_count`, `u32 string_table_offset`, `u32 string_table_size`.
- **String table:** `u32 count`, followed by `count` entries of `[u32 len][latin1/utf8 bytes]`.
- **Record table:** `record_count` entries of `[u32 name_str_idx][u32 type_len][type_str][u32 data_offset][u32 compressed_size][u64 timestamp]`. `data_offset` is relative to byte 24.
- **Record payload:** zlib-compressed sequence of `[u16 dtype][u16 count][u32 key_str_idx][count * 4-byte values]` where `dtype` is `0=i32`, `1=f32`, `2=string_idx`, `3=bool`.

## 2. `.arc` Archives (ARC v1)

- **Header (28 bytes):** `b"ARC\0"`, `u32 version (1)`, `u32 num_files`, `u32 num_parts`, `u32 parts_size`, `u32 strings_size`, `u32 toc_offset`.
- **TOC at `toc_offset`:** `num_parts` × 12-byte part entries (`offset, comp_size, uncomp_size`), followed by `strings_size` bytes of filenames, followed by `num_files` × 44-byte file entries. Storage type `1` is raw uncompressed; storage type `3` is chunked zlib parts.

## 3. `.tex` Textures & `.msh` 3D Models

- **`.tex`:** 12-byte header (`TEX\x01`, `u32 unk`, `u32 dds_size`) followed by a DDS payload (magic `DDSR` or `DDS `, DXT1/DXT3/DXT5 or 24/32-bit uncompressed).
- **`.msh` (v10/v11):** 4-byte magic (`MSH\n` or `MSH\x0b`) followed by `[u32 chunk_type][u32 chunk_size][payload]`.
  - Chunk `4`: Vertex buffer (`num_attrs`, `stride`, `num_verts`, `attr_ids[num_attrs]`, interleaved vertex data).
  - Chunk `5`: Index buffer (`num_tris`, `num_groups`, `u16[num_tris * 3]`).
  - Chunk `6`: Skeleton bone table; Chunk `3`: `AttachPoint` text definitions.

## 4. `Player.chr` & Caravan Stashes (`winsys.dxb`, `miscsys.dxb`)

- Unencrypted sequential stream of `[u32 key_len][ascii key][value]`.
- Structural delimiters use `begin_block` (`0xB01DFACE`) and `end_block` (`0xDEADC0DE`).
- Character names (`myPlayerName`) use UTF-16LE `[u32 char_count][u16 * char_count]`; record paths (`skillName`, `baseName`, `prefixName`, `suffixName`, `relicName`) use length-prefixed ASCII; base attributes (`Strength, Dexterity, Intelligence, Health, Energy`) are stored sequentially under `temp` `f32` tokens.
