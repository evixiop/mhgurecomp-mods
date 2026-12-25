0121AF00: 000094e5 ldr      r0, [r4]
0121AF04: 000050e3 cmp      r0, #0
0121AF08: 4d00000a beq      #0x121b044
0121AF0C: 0c1094e5 ldr      r1, [r4, #0xc]
0121AF10: 011181e0 add      r1, r1, r1, lsl #2
0121AF14: 010380e0 add      r0, r0, r1, lsl #6
0121AF18: 4b0e80e2 add      r0, r0, #0x4b0
0121AF1C: 2ad7dceb bl       #0x950bcc
0121AF20: 010050e3 cmp      r0, #1
0121AF24: 4600001a bne      #0x121b044
0121AF28: 0000a0e3 mov      r0, #0
0121AF2C: 1000c4e5 strb     r0, [r4, #0x10]
0121AF30: 0800c4e5 strb     r0, [r4, #8]
0121AF34: 140084e5 str      r0, [r4, #0x14]
0121AF38: 180084e5 str      r0, [r4, #0x18]
0121AF3C: 1c0084e5 str      r0, [r4, #0x1c]
0121AF40: 2500c4e5 strb     r0, [r4, #0x25]
0121AF44: ff00a0e3 mov      r0, #0xff
0121AF48: 2600c4e5 strb     r0, [r4, #0x26]
0121AF4C: 10d08de2 add      sp, sp, #0x10
0121AF50: f088bde8 pop      {r4, r5, r6, r7, fp, pc}
0121AF54: 0000a0e3 mov      r0, #0
0121AF58: 140084e5 str      r0, [r4, #0x14]
0121AF5C: 0300a0e3 mov      r0, #3
0121AF60: 0f3200e3 movw     r3, #0x20f
0121AF64: 832fa0e3 mov      r2, #0x20c
0121AF68: 0800c4e5 strb     r0, [r4, #8]
0121AF6C: 040094e5 ldr      r0, [r4, #4]
0121AF70: 010040e2 sub      r0, r0, #1
0121AF74: 801080e0 add      r1, r0, r0, lsl #1
0121AF78: 050050e3 cmp      r0, #5
0121AF7C: 03208130 addlo    r2, r1, r3
0121AF80: 010055e3 cmp      r5, #1
0121AF84: 0500000a beq      #0x121afa0
0121AF88: 020055e3 cmp      r5, #2
0121AF8C: 5150a003 moveq    r5, #0x51
0121AF90: 5210a003 moveq    r1, #0x52
0121AF94: 4150a013 movne    r5, #0x41
0121AF98: 4210a013 movne    r1, #0x42
0121AF9C: 010000ea b        #0x121afa8
0121AFA0: 4b50a0e3 mov      r5, #0x4b
0121AFA4: 4c10a0e3 mov      r1, #0x4c
0121AFA8: 050050e3 cmp      r0, #5
0121AFAC: 00508130 addlo    r5, r1, r0
0121AFB0: 000094e5 ldr      r0, [r4]
0121AFB4: 000050e3 cmp      r0, #0
0121AFB8: 2100000a beq      #0x121b044
0121AFBC: 0c1094e5 ldr      r1, [r4, #0xc]
0121AFC0: 010071e3 cmn      r1, #1
0121AFC4: 0900000a beq      #0x121aff0
0121AFC8: 003090e5 ldr      r3, [r0]
0121AFCC: 1e0a9fed vldr     s0, [pc, #0x78]
0121AFD0: 001ab7ee vmov.f32 s2, #1.000000e+00
0121AFD4: 787093e5 ldr      r7, [r3, #0x78]
0121AFD8: 0030a0e3 mov      r3, #0
0121AFDC: 400af0ee vmov.f32 s1, s0
0121AFE0: 37ff2fe1 blx      r7
0121AFE4: 000094e5 ldr      r0, [r4]
0121AFE8: 000050e3 cmp      r0, #0
0121AFEC: 1400000a beq      #0x121b044
0121AFF0: 0510a0e1 mov      r1, r5
0121AFF4: 0058b9eb bl       #0x70ffc
0121AFF8: 0060a0e1 mov      r6, r0
0121AFFC: 000056e3 cmp      r6, #0
0121B000: 0f00000a beq      #0x121b044
0121B004: 207094e4 ldr      r7, [r4], #0x20
0121B008: 0510a0e1 mov      r1, r5
0121B00C: 0700a0e1 mov      r0, r7
0121B010: 1158b9eb bl       #0x7105c
0121B014: 1910d6e5 ldrb     r1, [r6, #0x19]
0121B018: 1730a0e3 mov      r3, #0x17
0121B01C: 0220a0e3 mov      r2, #2
0121B020: 0b008de8 stm      sp, {r0, r1, r3}
0121B024: 0c208de5 str      r2, [sp, #0xc]
0121B028: 0400a0e1 mov      r0, r4
0121B02C: 0110a0e3 mov      r1, #1
0121B030: 0720a0e1 mov      r2, r7
0121B034: 0630a0e1 mov      r3, r6
0121B038: ea36bdeb bl       #0x168be8
0121B03C: 10d08de2 add      sp, sp, #0x10
0121B040: f088bde8 pop      {r4, r5, r6, r7, fp, pc}
0121B044: 10d08de2 add      sp, sp, #0x10
0121B048: f088bde8 pop      {r4, r5, r6, r7, fp, pc}
0121B04C: 00000000 andeq    r0, r0, r0
0121B050: 9a99d93f svclo    #0xd9999a
0121B054: 9a99193f svclo    #0x19999a
0121B058: 9a99993f svclo    #0x99999a
0121B05C: 000090e5 ldr      r0, [r0]
0121B060: 0c0090e5 ldr      r0, [r0, #0xc]
0121B064: 070000e2 and      r0, r0, #7
0121B068: 011040e2 sub      r1, r0, #1
0121B06C: 0000a0e3 mov      r0, #0
0121B070: 020051e3 cmp      r1, #2
0121B074: 01000033 movwlo   r0, #1
0121B078: 1eff2fe1 bx       lr
0121B07C: 0c1090e5 ldr      r1, [r0, #0xc]
0121B080: 010071e3 cmn      r1, #1
0121B084: 0000a003 moveq    r0, #0
0121B088: 1eff2f01 bxeq     lr
0121B08C: 000090e5 ldr      r0, [r0]
0121B090: 011181e0 add      r1, r1, r1, lsl #2
0121B094: 010380e0 add      r0, r0, r1, lsl #6
0121B098: b41400e3 movw     r1, #0x4b4
0121B09C: b10090e1 ldrh     r0, [r0, r1]
0121B0A0: 1eff2fe1 bx       lr
0121B0A4: 0c1090e5 ldr      r1, [r0, #0xc]
0121B0A8: 010071e3 cmn      r1, #1
0121B0AC: 0500000a beq      #0x121b0c8
0121B0B0: 000090e5 ldr      r0, [r0]
0121B0B4: 011181e0 add      r1, r1, r1, lsl #2
0121B0B8: 010380e0 add      r0, r0, r1, lsl #6
0121B0BC: 050c80e2 add      r0, r0, #0x500
0121B0C0: 000a90ed vldr     s0, [r0]
0121B0C4: 1eff2fe1 bx       lr
0121B0C8: 000a9fed vldr     s0, [pc]
0121B0CC: 1eff2fe1 bx       lr
0121B0D0: 00000000 andeq    r0, r0, r0
0121B0D4: 1eff2fe1 bx       lr
0121B0D8: 1eff2fe1 bx       lr
0121B0DC: 00482de9 push     {fp, lr}
0121B0E0: 000090e5 ldr      r0, [r0]
0121B0E4: 001090e5 ldr      r1, [r0]
0121B0E8: 281191e5 ldr      r1, [r1, #0x128]
0121B0EC: 31ff2fe1 blx      r1
0121B0F0: 0088bde8 pop      {fp, pc}
0121B0F4: f04d2de9 push     {r4, r5, r6, r7, r8, sl, fp, lr}
0121B0F8: 18b08de2 add      fp, sp, #0x18
0121B0FC: f0d04de2 sub      sp, sp, #0xf0
0121B100: 1fd0c3e7 bfc      sp, #0, #4
0121B104: 10508de2 add      r5, sp, #0x10
0121B108: 0040a0e1 mov      r4, r0
0121B10C: 0380a0e1 mov      r8, r3
0121B110: 0260a0e1 mov      r6, r2
0121B114: 0170a0e1 mov      r7, r1
0121B118: 0500a0e1 mov      r0, r5
0121B11C: 7b96b8eb bl       #0x40b10
0121B120: 08109be5 ldr      r1, [fp, #8]
0121B124: 000051e3 cmp      r1, #0
0121B128: 0100000a beq      #0x121b134
0121B12C: 100085e2 add      r0, r5, #0x10
0121B130: 1a04c4eb bl       #0x31c1a0
0121B134: 000094e5 ldr      r0, [r4]
0121B138: 541001e3 movw     r1, #0x1054
0121B13C: 0620a0e1 mov      r2, r6
0121B140: 0830a0e1 mov      r3, r8
0121B144: 0110d0e7 ldrb     r1, [r0, r1]
0121B148: 1c10cde5 strb     r1, [sp, #0x1c]
0121B14C: 001090e5 ldr      r1, [r0]
0121B150: 2c4191e5 ldr      r4, [r1, #0x12c]
0121B154: 0710a0e1 mov      r1, r7
0121B158: 00508de5 str      r5, [sp]
0121B15C: 34ff2fe1 blx      r4
0121B160: 0040a0e1 mov      r4, r0
0121B164: 0500a0e1 mov      r0, r5
0121B168: 7896b8eb bl       #0x40b50
0121B16C: 0400a0e1 mov      r0, r4
0121B170: 18d04be2 sub      sp, fp, #0x18
0121B174: f08dbde8 pop      {r4, r5, r6, r7, r8, sl, fp, pc}
0121B178: 000090e5 ldr      r0, [r0]
0121B17C: 001090e5 ldr      r1, [r0]
0121B180: 301191e5 ldr      r1, [r1, #0x130]
0121B184: 11ff2fe1 bx       r1
0121B188: f0482de9 push     {r4, r5, r6, r7, fp, lr}
0121B18C: c8009fe5 ldr      r0, [pc, #0xc8]
0121B190: 0070a0e3 mov      r7, #0
0121B194: 0410a0e3 mov      r1, #4
0121B198: 0820a0e3 mov      r2, #8
0121B19C: 0930a0e3 mov      r3, #9
0121B1A0: 0550a0e3 mov      r5, #5
0121B1A4: 0660a0e3 mov      r6, #6
0121B1A8: 00408fe0 add      r4, pc, r0
0121B1AC: 0100a0e3 mov      r0, #1
0121B1B0: 307084e5 str      r7, [r4, #0x30]
0121B1B4: 347084e5 str      r7, [r4, #0x34]
0121B1B8: 380084e5 str      r0, [r4, #0x38]
0121B1BC: 0200a0e3 mov      r0, #2
0121B1C0: 40c084e2 add      ip, r4, #0x40
0121B1C4: 3c0084e5 str      r0, [r4, #0x3c]
0121B1C8: 0300a0e3 mov      r0, #3
0121B1CC: 6f008ce8 stm      ip, {r0, r1, r2, r3, r5, r6}
0121B1D0: fe05a0e3 mov      r0, #0x3f800000
0121B1D4: 0118a0e3 mov      r1, #0x10000
0121B1D8: 0020a0e3 mov      r2, #0
0121B1DC: 0130a0e3 mov      r3, #1
0121B1E0: 000084e5 str      r0, [r4]
0121B1E4: 0201a0e3 mov      r0, #0x80000000
0121B1E8: 240084e5 str      r0, [r4, #0x24]
0121B1EC: 201084e5 str      r1, [r4, #0x20]
0121B1F0: 0f1891e2 adds     r1, r1, #0xf0000
0121B1F4: 0000a0e2 adc      r0, r0, #0
0121B1F8: 2c0084e5 str      r0, [r4, #0x2c]
0121B1FC: 281084e5 str      r1, [r4, #0x28]
0121B200: 7f00a0e3 mov      r0, #0x7f
0121B204: 0010a0e3 mov      r1, #0
0121B208: e45207eb bl       #0x13efda0
0121B20C: 040084e5 str      r0, [r4, #4]
0121B210: ff00a0e3 mov      r0, #0xff
0121B214: ff10a0e3 mov      r1, #0xff
0121B218: ff20a0e3 mov      r2, #0xff
0121B21C: ff30a0e3 mov      r3, #0xff
0121B220: de5207eb bl       #0x13efda0
0121B224: 080084e5 str      r0, [r4, #8]
0121B228: 0000a0e3 mov      r0, #0
0121B22C: 0010a0e3 mov      r1, #0
0121B230: 0020a0e3 mov      r2, #0
0121B234: 0030a0e3 mov      r3, #0
0121B238: d85207eb bl       #0x13efda0
0121B23C: 0c0084e5 str      r0, [r4, #0xc]
0121B240: ff0f0fe3 movw     r0, #0xffff
0121B244: b471c4e1 strh     r7, [r4, #0x14]
0121B248: 107084e5 str      r7, [r4, #0x10]
0121B24C: b801c4e1 strh     r0, [r4, #0x18]
0121B250: b601c4e1 strh     r0, [r4, #0x16]
0121B254: ba01c4e1 strh     r0, [r4, #0x1a]
0121B258: f088bde8 pop      {r4, r5, r6, r7, fp, pc}
0121B25C: 102df200 rscseq   r2, r2, r0, lsl sp
0121B260: 10402de9 push     {r4, lr}
0121B264: 0040a0e1 mov      r4, r0
0121B268: 0000a0e3 mov      r0, #0
0121B26C: 0010e0e3 mvn      r1, #0
0121B270: 000084e5 str      r0, [r4]
0121B274: 0400c4e5 strb     r0, [r4, #4]
0121B278: 081084e5 str      r1, [r4, #8]
0121B27C: 0c00c4e5 strb     r0, [r4, #0xc]
0121B280: 100084e5 str      r0, [r4, #0x10]
0121B284: 140084e5 str      r0, [r4, #0x14]
0121B288: 180084e5 str      r0, [r4, #0x18]
0121B28C: 200084e2 add      r0, r4, #0x20
0121B290: 4435bdeb bl       #0x1687a8
0121B294: 0400a0e1 mov      r0, r4
0121B298: 1080bde8 pop      {r4, pc}
0121B29C: 10402de9 push     {r4, lr}
0121B2A0: 0040a0e1 mov      r4, r0
0121B2A4: 0000a0e3 mov      r0, #0
0121B2A8: 2500c4e5 strb     r0, [r4, #0x25]
0121B2AC: ff00a0e3 mov      r0, #0xff
0121B2B0: 2600c4e5 strb     r0, [r4, #0x26]
0121B2B4: 200084e2 add      r0, r4, #0x20
0121B2B8: 8235bdeb bl       #0x1688c8
0121B2BC: 0400a0e1 mov      r0, r4
0121B2C0: 1080bde8 pop      {r4, pc}
0121B2C4: 001080e5 str      r1, [r0]
0121B2C8: 0010a0e3 mov      r1, #0
0121B2CC: 0020e0e3 mvn      r2, #0
0121B2D0: 0c10c0e5 strb     r1, [r0, #0xc]
0121B2D4: 0410c0e5 strb     r1, [r0, #4]
0121B2D8: 101080e5 str      r1, [r0, #0x10]
0121B2DC: 082080e5 str      r2, [r0, #8]
0121B2E0: 141080e5 str      r1, [r0, #0x14]
0121B2E4: 181080e5 str      r1, [r0, #0x18]
0121B2E8: 2510c0e5 strb     r1, [r0, #0x25]
0121B2EC: ff10a0e3 mov      r1, #0xff
0121B2F0: 2610c0e5 strb     r1, [r0, #0x26]
0121B2F4: 1eff2fe1 bx       lr
0121B2F8: 0c10c0e5 strb     r1, [r0, #0xc]
0121B2FC: 0010a0e3 mov      r1, #0
0121B300: 0410c0e5 strb     r1, [r0, #4]
0121B304: 101080e5 str      r1, [r0, #0x10]
0121B308: 082080e5 str      r2, [r0, #8]
0121B30C: 141080e5 str      r1, [r0, #0x14]
0121B310: 181080e5 str      r1, [r0, #0x18]
0121B314: 2510c0e5 strb     r1, [r0, #0x25]
0121B318: ff10a0e3 mov      r1, #0xff
0121B31C: 2610c0e5 strb     r1, [r0, #0x26]
0121B320: 1eff2fe1 bx       lr
0121B324: 10402de9 push     {r4, lr}
0121B328: 0040a0e1 mov      r4, r0
0121B32C: 000094e5 ldr      r0, [r4]
0121B330: 000050e3 cmp      r0, #0
0121B334: 1500000a beq      #0x121b390
0121B338: 0c1090e5 ldr      r1, [r0, #0xc]
0121B33C: 071001e2 and      r1, r1, #7
0121B340: 011041e2 sub      r1, r1, #1
0121B344: 020051e3 cmp      r1, #2
0121B348: 0e00002a bhs      #0x121b388
0121B34C: 141094e5 ldr      r1, [r4, #0x14]
0121B350: 181084e5 str      r1, [r4, #0x18]
0121B354: 101a01ee vmov     s2, r1
0121B358: 070a90ed vldr     s0, [r0, #0x1c]
0121B35C: 0400a0e1 mov      r0, r4
0121B360: 010a30ee vadd.f32 s0, s0, s2
0121B364: 050a84ed vstr     s0, [r4, #0x14]
0121B368: 090000eb bl       #0x121b394
0121B36C: 000094e5 ldr      r0, [r4]
0121B370: 558bb9eb bl       #0x7e0cc
0121B374: 000050e3 cmp      r0, #0
0121B378: 1080bd18 popne    {r4, pc}
0121B37C: 200084e2 add      r0, r4, #0x20
0121B380: 1040bde8 pop      {r4, lr}
0121B384: d638bdea b        #0x1696e4
0121B388: 0000a0e3 mov      r0, #0
0121B38C: 000084e5 str      r0, [r4]
0121B390: 1080bde8 pop      {r4, pc}
0121B394: 00482de9 push     {fp, lr}
0121B398: 0c10d0e5 ldrb     r1, [r0, #0xc]
0121B39C: 040051e3 cmp      r1, #4
0121B3A0: 0800008a bhi      #0x121b3c8
0121B3A4: 0111a0e1 lsl      r1, r1, #2
0121B3A8: 04208fe2 add      r2, pc, #4
0121B3AC: 021091e7 ldr      r1, [r1, r2]
0121B3B0: 02f081e0 add      pc, r1, r2
0121B3B4: 14000000 andeq    r0, r0, r4, lsl r0
0121B3B8: 6c000000 andeq    r0, r0, ip, rrx
0121B3BC: 78000000 andeq    r0, r0, r8, ror r0
0121B3C0: 84000000 andeq    r0, r0, r4, lsl #1
0121B3C4: 90000000 muleq    r0, r0, r0
0121B3C8: 0010a0e3 mov      r1, #0
0121B3CC: 141080e5 str      r1, [r0, #0x14]
0121B3D0: 0410d0e5 ldrb     r1, [r0, #4]
0121B3D4: 000051e3 cmp      r1, #0
0121B3D8: 0088bd18 popne    {fp, pc}
0121B3DC: 0110a0e3 mov      r1, #1
0121B3E0: 0410c0e5 strb     r1, [r0, #4]
0121B3E4: 002090e5 ldr      r2, [r0]
0121B3E8: 000052e3 cmp      r2, #0
0121B3EC: 08109015 ldrne    r1, [r0, #8]
0121B3F0: 01007113 cmnne    r1, #1
0121B3F4: 0800000a beq      #0x121b41c
0121B3F8: 000092e5 ldr      r0, [r2]
0121B3FC: 130a9fed vldr     s0, [pc, #0x4c]
0121B400: 001ab7ee vmov.f32 s2, #1.000000e+00
0121B404: 0030a0e3 mov      r3, #0
0121B408: 78c090e5 ldr      ip, [r0, #0x78]
0121B40C: 0200a0e1 mov      r0, r2
0121B410: ff2f0fe3 movw     r2, #0xffff
0121B414: 400af0ee vmov.f32 s1, s0
0121B418: 3cff2fe1 blx      ip
0121B41C: 0088bde8 pop      {fp, pc}
0121B420: 0010a0e3 mov      r1, #0
0121B424: 0048bde8 pop      {fp, lr}
0121B428: 1a0000ea b        #0x121b498
0121B42C: 0110a0e3 mov      r1, #1
0121B430: 0048bde8 pop      {fp, lr}
0121B434: 170000ea b        #0x121b498
0121B438: 0210a0e3 mov      r1, #2
0121B43C: 0048bde8 pop      {fp, lr}
0121B440: 140000ea b        #0x121b498
0121B444: 0310a0e3 mov      r1, #3
0121B448: 0048bde8 pop      {fp, lr}
0121B44C: 110000ea b        #0x121b498
0121B450: 00000000 andeq    r0, r0, r0
0121B454: 0010a0e3 mov      r1, #0
0121B458: 0020e0e3 mvn      r2, #0
0121B45C: 0c10c0e5 strb     r1, [r0, #0xc]
0121B460: 0410c0e5 strb     r1, [r0, #4]
0121B464: 101080e5 str      r1, [r0, #0x10]
0121B468: 082080e5 str      r2, [r0, #8]
0121B46C: 141080e5 str      r1, [r0, #0x14]
0121B470: 181080e5 str      r1, [r0, #0x18]
0121B474: 2510c0e5 strb     r1, [r0, #0x25]
0121B478: ff10a0e3 mov      r1, #0xff
0121B47C: 2610c0e5 strb     r1, [r0, #0x26]
0121B480: 1eff2fe1 bx       lr
0121B484: 0c10d0e5 ldrb     r1, [r0, #0xc]
0121B488: 0000a0e3 mov      r0, #0
0121B48C: 000051e3 cmp      r1, #0
0121B490: 01000003 movweq   r0, #1
0121B494: 1eff2fe1 bx       lr
0121B498: f0482de9 push     {r4, r5, r6, r7, fp, lr}
0121B49C: 10d04de2 sub      sp, sp, #0x10
0121B4A0: 0040a0e1 mov      r4, r0
0121B4A4: 0400d4e5 ldrb     r0, [r4, #4]
0121B4A8: 010050e3 cmp      r0, #1
0121B4AC: 2e00000a beq      #0x121b56c
0121B4B0: 000050e3 cmp      r0, #0
0121B4B4: 4100001a bne      #0x121b5c0
0121B4B8: 0100a0e3 mov      r0, #1
0121B4BC: 4750a0e3 mov      r5, #0x47
0121B4C0: 8b2fa0e3 mov      r2, #0x22c
0121B4C4: 0400c4e5 strb     r0, [r4, #4]
0121B4C8: 010041e2 sub      r0, r1, #1
0121B4CC: 030050e3 cmp      r0, #3
0121B4D0: 000094e5 ldr      r0, [r4]
0121B4D4: 47508132 addlo    r5, r1, #0x47
0121B4D8: 8b2f8132 addlo    r2, r1, #0x22c
0121B4DC: 000050e3 cmp      r0, #0
0121B4E0: 3600000a beq      #0x121b5c0
0121B4E4: 081094e5 ldr      r1, [r4, #8]
0121B4E8: 010071e3 cmn      r1, #1
0121B4EC: 0900000a beq      #0x121b518
0121B4F0: 003090e5 ldr      r3, [r0]
0121B4F4: 330adfed vldr     s1, [pc, #0xcc]
0121B4F8: 000ab1ee vmov.f32 s0, #4.000000e+00
0121B4FC: 001ab7ee vmov.f32 s2, #1.000000e+00
0121B500: 787093e5 ldr      r7, [r3, #0x78]
0121B504: 0030a0e3 mov      r3, #0
0121B508: 37ff2fe1 blx      r7
0121B50C: 000094e5 ldr      r0, [r4]
0121B510: 000050e3 cmp      r0, #0
0121B514: 2900000a beq      #0x121b5c0
0121B518: 0510a0e1 mov      r1, r5
0121B51C: b656b9eb bl       #0x70ffc
0121B520: 0060a0e1 mov      r6, r0
0121B524: 000056e3 cmp      r6, #0
0121B528: 2400000a beq      #0x121b5c0
0121B52C: 207094e4 ldr      r7, [r4], #0x20
0121B530: 0510a0e1 mov      r1, r5
0121B534: 0700a0e1 mov      r0, r7
0121B538: c756b9eb bl       #0x7105c
0121B53C: 1910d6e5 ldrb     r1, [r6, #0x19]
0121B540: 1730a0e3 mov      r3, #0x17
0121B544: 0220a0e3 mov      r2, #2
0121B548: 0b008de8 stm      sp, {r0, r1, r3}
0121B54C: 0c208de5 str      r2, [sp, #0xc]
0121B550: 0400a0e1 mov      r0, r4
0121B554: 0110a0e3 mov      r1, #1
0121B558: 0720a0e1 mov      r2, r7
0121B55C: 0630a0e1 mov      r3, r6
0121B560: a035bdeb bl       #0x168be8
0121B564: 10d08de2 add      sp, sp, #0x10
0121B568: f088bde8 pop      {r4, r5, r6, r7, fp, pc}
0121B56C: 000094e5 ldr      r0, [r4]
0121B570: 000050e3 cmp      r0, #0
0121B574: 1100000a beq      #0x121b5c0
0121B578: 081094e5 ldr      r1, [r4, #8]
0121B57C: 011181e0 add      r1, r1, r1, lsl #2
0121B580: 010380e0 add      r0, r0, r1, lsl #6
0121B584: 4b0e80e2 add      r0, r0, #0x4b0
0121B588: 8fd5dceb bl       #0x950bcc
0121B58C: 010050e3 cmp      r0, #1
0121B590: 0a00001a bne      #0x121b5c0
0121B594: 0000a0e3 mov      r0, #0
0121B598: 0010e0e3 mvn      r1, #0
0121B59C: 0c00c4e5 strb     r0, [r4, #0xc]
0121B5A0: 0400c4e5 strb     r0, [r4, #4]
0121B5A4: 100084e5 str      r0, [r4, #0x10]
0121B5A8: 081084e5 str      r1, [r4, #8]
0121B5AC: 140084e5 str      r0, [r4, #0x14]
0121B5B0: 180084e5 str      r0, [r4, #0x18]
0121B5B4: 2500c4e5 strb     r0, [r4, #0x25]
0121B5B8: ff00a0e3 mov      r0, #0xff
0121B5BC: 2600c4e5 strb     r0, [r4, #0x26]
0121B5C0: 10d08de2 add      sp, sp, #0x10
0121B5C4: f088bde8 pop      {r4, r5, r6, r7, fp, pc}
0121B5C8: 00000000 andeq    r0, r0, r0
0121B5CC: 000090e5 ldr      r0, [r0]
0121B5D0: 0c0090e5 ldr      r0, [r0, #0xc]
0121B5D4: 070000e2 and      r0, r0, #7
0121B5D8: 011040e2 sub      r1, r0, #1
0121B5DC: 0000a0e3 mov      r0, #0
0121B5E0: 020051e3 cmp      r1, #2
0121B5E4: 01000033 movwlo   r0, #1
0121B5E8: 1eff2fe1 bx       lr
0121B5EC: 081090e5 ldr      r1, [r0, #8]
0121B5F0: 010071e3 cmn      r1, #1
0121B5F4: 0000a003 moveq    r0, #0
0121B5F8: 1eff2f01 bxeq     lr
0121B5FC: 000090e5 ldr      r0, [r0]