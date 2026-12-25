0016C0C0: f04f2de9 push     {r4, r5, r6, r7, r8, sb, sl, fp, lr}
0016C0C4: 1cb08de2 add      fp, sp, #0x1c
0016C0C8: 53df4de2 sub      sp, sp, #0x14c
0016C0CC: 1fd0c3e7 bfc      sp, #0, #4
0016C0D0: 0060a0e1 mov      r6, r0
0016C0D4: 0250a0e1 mov      r5, r2
0016C0D8: 280401e3 movw     r0, #0x1428
0016C0DC: 00a0a0e3 mov      sl, #0
0016C0E0: 0140a0e1 mov      r4, r1
0016C0E4: 000085e0 add      r0, r5, r0
0016C0E8: fca08de5 str      sl, [sp, #0xfc]
0016C0EC: cca08de5 str      sl, [sp, #0xcc]
0016C0F0: 9ca08de5 str      sl, [sp, #0x9c]
0016C0F4: 6ca08de5 str      sl, [sp, #0x6c]
0016C0F8: 0ca18de5 str      sl, [sp, #0x10c]
0016C0FC: dca08de5 str      sl, [sp, #0xdc]
0016C100: aca08de5 str      sl, [sp, #0xac]
0016C104: 7ca08de5 str      sl, [sp, #0x7c]
0016C108: 5ca08de5 str      sl, [sp, #0x5c]
0016C10C: 4ca08de5 str      sl, [sp, #0x4c]
0016C110: 3ca08de5 str      sl, [sp, #0x3c]
0016C114: 28008de5 str      r0, [sp, #0x28]
0016C118: 90008de2 add      r0, sp, #0x90
0016C11C: 180080e2 add      r0, r0, #0x18
0016C120: 24008de5 str      r0, [sp, #0x24]
0016C124: f0008de2 add      r0, sp, #0xf0
0016C128: 180080e2 add      r0, r0, #0x18
0016C12C: 20008de5 str      r0, [sp, #0x20]
0016C130: 130e8de2 add      r0, sp, #0x130
0016C134: 080080e3 orr      r0, r0, #8
0016C138: 1c008de5 str      r0, [sp, #0x1c]
0016C13C: 000000ea b        #0x16c144
0016C140: 01a08ae2 add      sl, sl, #1
0016C144: 840094e5 ldr      r0, [r4, #0x84]
0016C148: 0010a0e3 mov      r1, #0
0016C14C: 000050e3 cmp      r0, #0
0016C150: 0600000a beq      #0x16c170
0016C154: 002090e5 ldr      r2, [r0]
0016C158: 881094e5 ldr      r1, [r4, #0x88]
0016C15C: 442092e5 ldr      r2, [r2, #0x44]
0016C160: 32ff2fe1 blx      r2
0016C164: 000050e3 cmp      r0, #0
0016C168: 0010a0e3 mov      r1, #0
0016C16C: 04109015 ldrne    r1, [r0, #4]
0016C170: 01005ae1 cmp      sl, r1
0016C174: 1902002a bhs      #0x16c9e0
0016C178: 840094e5 ldr      r0, [r4, #0x84]
0016C17C: 000050e3 cmp      r0, #0
0016C180: eeffff0a beq      #0x16c140
0016C184: 002090e5 ldr      r2, [r0]
0016C188: 881094e5 ldr      r1, [r4, #0x88]
0016C18C: 442092e5 ldr      r2, [r2, #0x44]
0016C190: 32ff2fe1 blx      r2
0016C194: 000050e3 cmp      r0, #0
0016C198: 04109015 ldrne    r1, [r0, #4]
0016C19C: 0a005111 cmpne    r1, sl
0016C1A0: e6ffff9a bls      #0x16c140
0016C1A4: 080090e5 ldr      r0, [r0, #8]
0016C1A8: 0a0190e7 ldr      r0, [r0, sl, lsl #2]
0016C1AC: 000050e3 cmp      r0, #0
0016C1B0: 2c008de5 str      r0, [sp, #0x2c]
0016C1B4: e1ffff0a beq      #0x16c140
0016C1B8: 0500a0e1 mov      r0, r5
0016C1BC: bb13fceb bl       #0x710b0
0016C1C0: 0070a0e1 mov      r7, r0
0016C1C4: 000057e3 cmp      r7, #0
0016C1C8: 0402000a beq      #0x16c9e0
0016C1CC: 0500a0e1 mov      r0, r5
0016C1D0: d147fceb bl       #0x7e11c
0016C1D4: 000050e3 cmp      r0, #0
0016C1D8: 0002001a bne      #0x16c9e0
0016C1DC: 1c0094e5 ldr      r0, [r4, #0x1c]
0016C1E0: 0a0080e0 add      r0, r0, sl
0016C1E4: 3f0050e3 cmp      r0, #0x3f
0016C1E8: d4ffff8a bhi      #0x16c140
0016C1EC: 800286e0 add      r0, r6, r0, lsl #5
0016C1F0: 301002e3 movw     r1, #0x2030
0016C1F4: 0180d0e7 ldrb     r8, [r0, r1]
0016C1F8: 030058e3 cmp      r8, #3
0016C1FC: 1000000a beq      #0x16c244
0016C200: 020058e3 cmp      r8, #2
0016C204: 2400000a beq      #0x16c29c
0016C208: 010058e3 cmp      r8, #1
0016C20C: cbffff1a bne      #0x16c140
0016C210: 341002e3 movw     r1, #0x2034
0016C214: 3c2002e3 movw     r2, #0x203c
0016C218: 383002e3 movw     r3, #0x2038
0016C21C: 011090e7 ldr      r1, [r0, r1]
0016C220: 3c118de5 str      r1, [sp, #0x13c]
0016C224: 811da0e3 mov      r1, #0x2040
0016C228: 011090e7 ldr      r1, [r0, r1]
0016C22C: 022090e7 ldr      r2, [r0, r2]
0016C230: 030090e7 ldr      r0, [r0, r3]
0016C234: 30018de5 str      r0, [sp, #0x130]
0016C238: 1c009de5 ldr      r0, [sp, #0x1c]
0016C23C: 34218de5 str      r2, [sp, #0x134]
0016C240: 2a0000ea b        #0x16c2f0
0016C244: 341002e3 movw     r1, #0x2034
0016C248: 3c2002e3 movw     r2, #0x203c
0016C24C: 383002e3 movw     r3, #0x2038
0016C250: 011090e7 ldr      r1, [r0, r1]
0016C254: b0108de5 str      r1, [sp, #0xb0]
0016C258: 811da0e3 mov      r1, #0x2040
0016C25C: 011090e7 ldr      r1, [r0, r1]
0016C260: 022090e7 ldr      r2, [r0, r2]
0016C264: 033090e7 ldr      r3, [r0, r3]
0016C268: 90308de5 str      r3, [sp, #0x90]
0016C26C: 94208de5 str      r2, [sp, #0x94]
0016C270: 98108de5 str      r1, [sp, #0x98]
0016C274: 4c1002e3 movw     r1, #0x204c
0016C278: 482002e3 movw     r2, #0x2048
0016C27C: 443002e3 movw     r3, #0x2044
0016C280: 011090e7 ldr      r1, [r0, r1]
0016C284: 022090e7 ldr      r2, [r0, r2]
0016C288: 030090e7 ldr      r0, [r0, r3]
0016C28C: a0008de5 str      r0, [sp, #0xa0]
0016C290: 24009de5 ldr      r0, [sp, #0x24]
0016C294: a4208de5 str      r2, [sp, #0xa4]
0016C298: 140000ea b        #0x16c2f0
0016C29C: 341002e3 movw     r1, #0x2034
0016C2A0: 3c2002e3 movw     r2, #0x203c
0016C2A4: 383002e3 movw     r3, #0x2038
0016C2A8: 011090e7 ldr      r1, [r0, r1]
0016C2AC: 10118de5 str      r1, [sp, #0x110]
0016C2B0: 811da0e3 mov      r1, #0x2040
0016C2B4: 011090e7 ldr      r1, [r0, r1]
0016C2B8: 022090e7 ldr      r2, [r0, r2]
0016C2BC: 033090e7 ldr      r3, [r0, r3]
0016C2C0: f0308de5 str      r3, [sp, #0xf0]
0016C2C4: f4208de5 str      r2, [sp, #0xf4]
0016C2C8: f8108de5 str      r1, [sp, #0xf8]
0016C2CC: 4c1002e3 movw     r1, #0x204c
0016C2D0: 482002e3 movw     r2, #0x2048
0016C2D4: 443002e3 movw     r3, #0x2044
0016C2D8: 011090e7 ldr      r1, [r0, r1]
0016C2DC: 022090e7 ldr      r2, [r0, r2]
0016C2E0: 030090e7 ldr      r0, [r0, r3]
0016C2E4: 00018de5 str      r0, [sp, #0x100]
0016C2E8: 20009de5 ldr      r0, [sp, #0x20]
0016C2EC: 04218de5 str      r2, [sp, #0x104]
0016C2F0: 001080e5 str      r1, [r0]
0016C2F4: ff1f0fe3 movw     r1, #0xffff
0016C2F8: b000d7e1 ldrh     r0, [r7]
0016C2FC: 010050e1 cmp      r0, r1
0016C300: 8effff0a beq      #0x16c140
0016C304: 0090a0e3 mov      sb, #0
0016C308: 000095e5 ldr      r0, [r5]
0016C30C: bc10d7e1 ldrh     r1, [r7, #0xc]
0016C310: 702390e5 ldr      r2, [r0, #0x370]
0016C314: 0500a0e1 mov      r0, r5
0016C318: 32ff2fe1 blx      r2
0016C31C: 000050e3 cmp      r0, #0
0016C320: ec00001a bne      #0x16c6d8
0016C324: 3a00d4e5 ldrb     r0, [r4, #0x3a]
0016C328: 080040e2 sub      r0, r0, #8
0016C32C: 3d0050e3 cmp      r0, #0x3d
0016C330: 6400008a bhi      #0x16c4c8
0016C334: 0001a0e1 lsl      r0, r0, #2
0016C338: 04108fe2 add      r1, pc, #4
0016C33C: 010090e7 ldr      r0, [r0, r1]
0016C340: 01f080e0 add      pc, r0, r1
0016C344: 64010000 andeq    r0, r0, r4, ror #2
0016C348: 74010000 andeq    r0, r0, r4, ror r1
0016C34C: 84010000 andeq    r0, r0, r4, lsl #3
0016C350: 84010000 andeq    r0, r0, r4, lsl #3
0016C354: 84010000 andeq    r0, r0, r4, lsl #3
0016C358: 84010000 andeq    r0, r0, r4, lsl #3
0016C35C: 84010000 andeq    r0, r0, r4, lsl #3
0016C360: 84010000 andeq    r0, r0, r4, lsl #3
0016C364: 84010000 andeq    r0, r0, r4, lsl #3
0016C368: 84010000 andeq    r0, r0, r4, lsl #3
0016C36C: 84010000 andeq    r0, r0, r4, lsl #3
0016C370: 84010000 andeq    r0, r0, r4, lsl #3
0016C374: 84010000 andeq    r0, r0, r4, lsl #3
0016C378: 84010000 andeq    r0, r0, r4, lsl #3
0016C37C: 84010000 andeq    r0, r0, r4, lsl #3
0016C380: 84010000 andeq    r0, r0, r4, lsl #3
0016C384: 84010000 andeq    r0, r0, r4, lsl #3
0016C388: 84010000 andeq    r0, r0, r4, lsl #3
0016C38C: 84010000 andeq    r0, r0, r4, lsl #3
0016C390: 84010000 andeq    r0, r0, r4, lsl #3
0016C394: 84010000 andeq    r0, r0, r4, lsl #3
0016C398: 84010000 andeq    r0, r0, r4, lsl #3
0016C39C: 84010000 andeq    r0, r0, r4, lsl #3
0016C3A0: 84010000 andeq    r0, r0, r4, lsl #3
0016C3A4: 84010000 andeq    r0, r0, r4, lsl #3
0016C3A8: 84010000 andeq    r0, r0, r4, lsl #3
0016C3AC: 84010000 andeq    r0, r0, r4, lsl #3
0016C3B0: 84010000 andeq    r0, r0, r4, lsl #3
0016C3B4: 84010000 andeq    r0, r0, r4, lsl #3
0016C3B8: f8000000 strdeq   r0, r1, [r0], -r8
0016C3BC: f8000000 strdeq   r0, r1, [r0], -r8
0016C3C0: f8000000 strdeq   r0, r1, [r0], -r8
0016C3C4: f8000000 strdeq   r0, r1, [r0], -r8
0016C3C8: f8000000 strdeq   r0, r1, [r0], -r8
0016C3CC: f8000000 strdeq   r0, r1, [r0], -r8
0016C3D0: f8000000 strdeq   r0, r1, [r0], -r8
0016C3D4: f8000000 strdeq   r0, r1, [r0], -r8
0016C3D8: f8000000 strdeq   r0, r1, [r0], -r8
0016C3DC: f8000000 strdeq   r0, r1, [r0], -r8
0016C3E0: f8000000 strdeq   r0, r1, [r0], -r8
0016C3E4: 84010000 andeq    r0, r0, r4, lsl #3
0016C3E8: 84010000 andeq    r0, r0, r4, lsl #3
0016C3EC: 84010000 andeq    r0, r0, r4, lsl #3
0016C3F0: 84010000 andeq    r0, r0, r4, lsl #3
0016C3F4: 84010000 andeq    r0, r0, r4, lsl #3
0016C3F8: 84010000 andeq    r0, r0, r4, lsl #3
0016C3FC: 84010000 andeq    r0, r0, r4, lsl #3
0016C400: 84010000 andeq    r0, r0, r4, lsl #3
0016C404: 84010000 andeq    r0, r0, r4, lsl #3
0016C408: 84010000 andeq    r0, r0, r4, lsl #3
0016C40C: 84010000 andeq    r0, r0, r4, lsl #3
0016C410: 84010000 andeq    r0, r0, r4, lsl #3
0016C414: 84010000 andeq    r0, r0, r4, lsl #3
0016C418: 84010000 andeq    r0, r0, r4, lsl #3
0016C41C: 84010000 andeq    r0, r0, r4, lsl #3
0016C420: 84010000 andeq    r0, r0, r4, lsl #3
0016C424: 84010000 andeq    r0, r0, r4, lsl #3
0016C428: 84010000 andeq    r0, r0, r4, lsl #3
0016C42C: 84010000 andeq    r0, r0, r4, lsl #3
0016C430: 84010000 andeq    r0, r0, r4, lsl #3
0016C434: 84010000 andeq    r0, r0, r4, lsl #3
0016C438: 64010000 andeq    r0, r0, r4, ror #2
0016C43C: 0a00d7e5 ldrb     r0, [r7, #0xa]
0016C440: 040010e3 tst      r0, #4
0016C444: a300000a beq      #0x16c6d8
0016C448: 28009de5 ldr      r0, [sp, #0x28]
0016C44C: 000090e5 ldr      r0, [r0]
0016C450: 000590e5 ldr      r0, [r0, #0x500]
0016C454: 001089e0 add      r1, sb, r0
0016C458: 0000a0e3 mov      r0, #0
0016C45C: ff0051e3 cmp      r1, #0xff
0016C460: 4600008a bhi      #0x16c580
0016C464: 812286e0 add      r2, r6, r1, lsl #5
0016C468: 1c10d2e5 ldrb     r1, [r2, #0x1c]
0016C46C: 030051e3 cmp      r1, #3
0016C470: 2200000a beq      #0x16c500
0016C474: 020051e3 cmp      r1, #2
0016C478: 3000000a beq      #0x16c540
0016C47C: 010051e3 cmp      r1, #1
0016C480: 3e00001a bne      #0x16c580
0016C484: 200092e5 ldr      r0, [r2, #0x20]
0016C488: 2c018de5 str      r0, [sp, #0x12c]
0016C48C: 240092e5 ldr      r0, [r2, #0x24]
0016C490: 283092e5 ldr      r3, [r2, #0x28]
0016C494: 2c2092e5 ldr      r2, [r2, #0x2c]
0016C498: 20018de5 str      r0, [sp, #0x120]
0016C49C: 24318de5 str      r3, [sp, #0x124]
0016C4A0: 28218de5 str      r2, [sp, #0x128]
0016C4A4: 340000ea b        #0x16c57c
0016C4A8: 0a00d7e5 ldrb     r0, [r7, #0xa]
0016C4AC: 030010e3 tst      r0, #3
0016C4B0: e4ffff1a bne      #0x16c448
0016C4B4: 870000ea b        #0x16c6d8
0016C4B8: 0a00d7e5 ldrb     r0, [r7, #0xa]
0016C4BC: 180010e3 tst      r0, #0x18
0016C4C0: e0ffff1a bne      #0x16c448
0016C4C4: 830000ea b        #0x16c6d8
0016C4C8: ba00d7e1 ldrh     r0, [r7, #0xa]
0016C4CC: 521100e3 movw     r1, #0x152
0016C4D0: 010010e1 tst      r0, r1
0016C4D4: 7f00001a bne      #0x16c6d8
0016C4D8: 020910e3 tst      r0, #0x8000
0016C4DC: d9ffff0a beq      #0x16c448
0016C4E0: 0500a0e1 mov      r0, r5
0016C4E4: b34ffdeb bl       #0xc03b8
0016C4E8: 010050e3 cmp      r0, #1
0016C4EC: 7900001a bne      #0x16c6d8
0016C4F0: 3000d4e5 ldrb     r0, [r4, #0x30]
0016C4F4: 040010e3 tst      r0, #4
0016C4F8: d2ffff1a bne      #0x16c448
0016C4FC: 750000ea b        #0x16c6d8
0016C500: 200092e5 ldr      r0, [r2, #0x20]
0016C504: 06c0a0e1 mov      ip, r6
0016C508: 60e08de2 add      lr, sp, #0x60
0016C50C: 80008de5 str      r0, [sp, #0x80]
0016C510: 240092e5 ldr      r0, [r2, #0x24]
0016C514: 283092e5 ldr      r3, [r2, #0x28]
0016C518: 2c6092e5 ldr      r6, [r2, #0x2c]
0016C51C: 49008ee8 stm      lr, {r0, r3, r6}
0016C520: 0c60a0e1 mov      r6, ip
0016C524: 300092e5 ldr      r0, [r2, #0x30]
0016C528: 343092e5 ldr      r3, [r2, #0x34]
0016C52C: 382092e5 ldr      r2, [r2, #0x38]
0016C530: 70008de5 str      r0, [sp, #0x70]
0016C534: 74308de5 str      r3, [sp, #0x74]
0016C538: 78208de5 str      r2, [sp, #0x78]
0016C53C: 0e0000ea b        #0x16c57c
0016C540: 200092e5 ldr      r0, [r2, #0x20]
0016C544: 06c0a0e1 mov      ip, r6
0016C548: c0e08de2 add      lr, sp, #0xc0
0016C54C: e0008de5 str      r0, [sp, #0xe0]
0016C550: 240092e5 ldr      r0, [r2, #0x24]
0016C554: 283092e5 ldr      r3, [r2, #0x28]
0016C558: 2c6092e5 ldr      r6, [r2, #0x2c]
0016C55C: 49008ee8 stm      lr, {r0, r3, r6}
0016C560: 0c60a0e1 mov      r6, ip
0016C564: 300092e5 ldr      r0, [r2, #0x30]
0016C568: 343092e5 ldr      r3, [r2, #0x34]
0016C56C: 382092e5 ldr      r2, [r2, #0x38]
0016C570: d0008de5 str      r0, [sp, #0xd0]
0016C574: d4308de5 str      r3, [sp, #0xd4]
0016C578: d8208de5 str      r2, [sp, #0xd8]
0016C57C: 0100a0e1 mov      r0, r1
0016C580: 030058e3 cmp      r8, #3
0016C584: 1000000a beq      #0x16c5cc
0016C588: 020058e3 cmp      r8, #2
0016C58C: 1b00000a beq      #0x16c600
0016C590: 010058e3 cmp      r8, #1
0016C594: 4f00001a bne      #0x16c6d8
0016C598: 030050e3 cmp      r0, #3
0016C59C: 2400000a beq      #0x16c634
0016C5A0: 020050e3 cmp      r0, #2
0016C5A4: 2900000a beq      #0x16c650
0016C5A8: 010050e3 cmp      r0, #1
0016C5AC: 4900001a bne      #0x16c6d8
0016C5B0: 130e8de2 add      r0, sp, #0x130
0016C5B4: 121e8de2 add      r1, sp, #0x120
0016C5B8: 50208de2 add      r2, sp, #0x50
0016C5BC: d5eaffeb bl       #0x167118
0016C5C0: 010050e3 cmp      r0, #1
0016C5C4: 4300001a bne      #0x16c6d8
0016C5C8: 480000ea b        #0x16c6f0
0016C5CC: 030050e3 cmp      r0, #3
0016C5D0: 2500000a beq      #0x16c66c
0016C5D4: 020050e3 cmp      r0, #2
0016C5D8: 2a00000a beq      #0x16c688
0016C5DC: 010050e3 cmp      r0, #1
0016C5E0: 3c00001a bne      #0x16c6d8
0016C5E4: 90008de2 add      r0, sp, #0x90
0016C5E8: 121e8de2 add      r1, sp, #0x120
0016C5EC: 50208de2 add      r2, sp, #0x50
0016C5F0: 5eefffeb bl       #0x168370
0016C5F4: 010050e3 cmp      r0, #1
0016C5F8: 3600001a bne      #0x16c6d8
0016C5FC: 400000ea b        #0x16c704
0016C600: 030050e3 cmp      r0, #3
0016C604: 2600000a beq      #0x16c6a4
0016C608: 020050e3 cmp      r0, #2
0016C60C: 2b00000a beq      #0x16c6c0
0016C610: 010050e3 cmp      r0, #1
0016C614: 2f00001a bne      #0x16c6d8
0016C618: f0008de2 add      r0, sp, #0xf0
0016C61C: 121e8de2 add      r1, sp, #0x120
0016C620: 50208de2 add      r2, sp, #0x50
0016C624: 4eeeffeb bl       #0x167f64
0016C628: 010050e3 cmp      r0, #1
0016C62C: 2900001a bne      #0x16c6d8
0016C630: 3a0000ea b        #0x16c720
0016C634: 130e8de2 add      r0, sp, #0x130
0016C638: 60108de2 add      r1, sp, #0x60
0016C63C: 50208de2 add      r2, sp, #0x50
0016C640: 0eefffeb bl       #0x168280
0016C644: 010050e3 cmp      r0, #1
0016C648: 2200001a bne      #0x16c6d8
0016C64C: 490000ea b        #0x16c778
0016C650: 130e8de2 add      r0, sp, #0x130
0016C654: c0108de2 add      r1, sp, #0xc0
0016C658: 50208de2 add      r2, sp, #0x50
0016C65C: cdeeffeb bl       #0x168198
0016C660: 010050e3 cmp      r0, #1
0016C664: 1b00001a bne      #0x16c6d8
0016C668: 4f0000ea b        #0x16c7ac
0016C66C: 90008de2 add      r0, sp, #0x90
0016C670: 60108de2 add      r1, sp, #0x60
0016C674: 50208de2 add      r2, sp, #0x50
0016C678: 72efffeb bl       #0x168448
0016C67C: 010050e3 cmp      r0, #1
0016C680: 1400001a bne      #0x16c6d8
0016C684: 550000ea b        #0x16c7e0
0016C688: 90008de2 add      r0, sp, #0x90
0016C68C: c0108de2 add      r1, sp, #0xc0
0016C690: 50208de2 add      r2, sp, #0x50
0016C694: 50efffeb bl       #0x1683dc
0016C698: 010050e3 cmp      r0, #1
0016C69C: 0d00001a bne      #0x16c6d8
0016C6A0: 550000ea b        #0x16c7fc
0016C6A4: f0008de2 add      r0, sp, #0xf0
0016C6A8: 60108de2 add      r1, sp, #0x60
0016C6AC: 50208de2 add      r2, sp, #0x50
0016C6B0: 10efffeb bl       #0x1682f8
0016C6B4: 010050e3 cmp      r0, #1
0016C6B8: 0600001a bne      #0x16c6d8
0016C6BC: 550000ea b        #0x16c818
0016C6C0: f0008de2 add      r0, sp, #0xf0
0016C6C4: c0108de2 add      r1, sp, #0xc0
0016C6C8: 50208de2 add      r2, sp, #0x50
0016C6CC: 22edffeb bl       #0x167b5c
0016C6D0: 010050e3 cmp      r0, #1
0016C6D4: 6700000a beq      #0x16c878
0016C6D8: bc02f7e1 ldrh     r0, [r7, #0x2c]!
0016C6DC: ff1f0fe3 movw     r1, #0xffff
0016C6E0: 019089e2 add      sb, sb, #1
0016C6E4: 010050e1 cmp      r0, r1
0016C6E8: 06ffff1a bne      #0x16c308
0016C6EC: 93feffea b        #0x16c140
0016C6F0: 132e8de2 add      r2, sp, #0x130
0016C6F4: 40308de2 add      r3, sp, #0x40
0016C6F8: 070092e8 ldm      r2, {r0, r1, r2}
0016C6FC: 070083e8 stm      r3, {r0, r1, r2}
0016C700: 160000ea b        #0x16c760
0016C704: 240a9ded vldr     s0, [sp, #0x90]
0016C708: 251a9ded vldr     s2, [sp, #0x94]
0016C70C: 262a9ded vldr     s4, [sp, #0x98]
0016C710: 283a9ded vldr     s6, [sp, #0xa0]
0016C714: 294a9ded vldr     s8, [sp, #0xa4]
0016C718: 2a5a9ded vldr     s10, [sp, #0xa8]
0016C71C: 050000ea b        #0x16c738
0016C720: 3c0a9ded vldr     s0, [sp, #0xf0]
0016C724: 3d1a9ded vldr     s2, [sp, #0xf4]
0016C728: 3e2a9ded vldr     s4, [sp, #0xf8]
0016C72C: 403a9ded vldr     s6, [sp, #0x100]
0016C730: 414a9ded vldr     s8, [sp, #0x104]
0016C734: 425a9ded vldr     s10, [sp, #0x108]
0016C738: 030a30ee vadd.f32 s0, s0, s6
0016C73C: 006ab6ee vmov.f32 s12, #5.000000e-01
0016C740: 041a31ee vadd.f32 s2, s2, s8
0016C744: 052a32ee vadd.f32 s4, s4, s10
0016C748: 060a20ee vmul.f32 s0, s0, s12
0016C74C: 061a21ee vmul.f32 s2, s2, s12
0016C750: 100a8ded vstr     s0, [sp, #0x40]
0016C754: 060a22ee vmul.f32 s0, s4, s12
0016C758: 111a8ded vstr     s2, [sp, #0x44]
0016C75C: 120a8ded vstr     s0, [sp, #0x48]
0016C760: 0000a0e3 mov      r0, #0
0016C764: 20219de5 ldr      r2, [sp, #0x120]
0016C768: 24119de5 ldr      r1, [sp, #0x124]
0016C76C: 4c008de5 str      r0, [sp, #0x4c]
0016C770: 28019de5 ldr      r0, [sp, #0x128]
0016C774: 600000ea b        #0x16c8fc
0016C778: 132e8de2 add      r2, sp, #0x130
0016C77C: 40308de2 add      r3, sp, #0x40
0016C780: 006ab6ee vmov.f32 s12, #5.000000e-01
0016C784: 070092e8 ldm      r2, {r0, r1, r2}
0016C788: 070083e8 stm      r3, {r0, r1, r2}
0016C78C: 0000a0e3 mov      r0, #0
0016C790: 1e0a9ded vldr     s0, [sp, #0x78]
0016C794: 181a9ded vldr     s2, [sp, #0x60]
0016C798: 192a9ded vldr     s4, [sp, #0x64]
0016C79C: 1a3a9ded vldr     s6, [sp, #0x68]
0016C7A0: 1c4a9ded vldr     s8, [sp, #0x70]
0016C7A4: 1d5a9ded vldr     s10, [sp, #0x74]
0016C7A8: 490000ea b        #0x16c8d4
0016C7AC: 132e8de2 add      r2, sp, #0x130
0016C7B0: 40308de2 add      r3, sp, #0x40
0016C7B4: 006ab6ee vmov.f32 s12, #5.000000e-01
0016C7B8: 070092e8 ldm      r2, {r0, r1, r2}
0016C7BC: 070083e8 stm      r3, {r0, r1, r2}
0016C7C0: 0000a0e3 mov      r0, #0
0016C7C4: 360a9ded vldr     s0, [sp, #0xd8]
0016C7C8: 301a9ded vldr     s2, [sp, #0xc0]
0016C7CC: 312a9ded vldr     s4, [sp, #0xc4]
0016C7D0: 323a9ded vldr     s6, [sp, #0xc8]
0016C7D4: 344a9ded vldr     s8, [sp, #0xd0]
0016C7D8: 355a9ded vldr     s10, [sp, #0xd4]
0016C7DC: 3c0000ea b        #0x16c8d4
0016C7E0: 240a9ded vldr     s0, [sp, #0x90]
0016C7E4: 251a9ded vldr     s2, [sp, #0x94]
0016C7E8: 262a9ded vldr     s4, [sp, #0x98]
0016C7EC: 283a9ded vldr     s6, [sp, #0xa0]
0016C7F0: 294a9ded vldr     s8, [sp, #0xa4]
0016C7F4: 2a5a9ded vldr     s10, [sp, #0xa8]
0016C7F8: 0c0000ea b        #0x16c830
0016C7FC: 240a9ded vldr     s0, [sp, #0x90]
0016C800: 251a9ded vldr     s2, [sp, #0x94]
0016C804: 262a9ded vldr     s4, [sp, #0x98]
0016C808: 283a9ded vldr     s6, [sp, #0xa0]
0016C80C: 294a9ded vldr     s8, [sp, #0xa4]
0016C810: 2a5a9ded vldr     s10, [sp, #0xa8]
0016C814: 1d0000ea b        #0x16c890
0016C818: 3c0a9ded vldr     s0, [sp, #0xf0]
0016C81C: 3d1a9ded vldr     s2, [sp, #0xf4]
0016C820: 3e2a9ded vldr     s4, [sp, #0xf8]
0016C824: 403a9ded vldr     s6, [sp, #0x100]
0016C828: 414a9ded vldr     s8, [sp, #0x104]
0016C82C: 425a9ded vldr     s10, [sp, #0x108]
0016C830: 030a30ee vadd.f32 s0, s0, s6
0016C834: 006ab6ee vmov.f32 s12, #5.000000e-01
0016C838: 041a31ee vadd.f32 s2, s2, s8
0016C83C: 052a32ee vadd.f32 s4, s4, s10
0016C840: 1a3a9ded vldr     s6, [sp, #0x68]
0016C844: 1c4a9ded vldr     s8, [sp, #0x70]
0016C848: 1d5a9ded vldr     s10, [sp, #0x74]
0016C84C: 0000a0e3 mov      r0, #0
0016C850: 060a20ee vmul.f32 s0, s0, s12
0016C854: 061a21ee vmul.f32 s2, s2, s12
0016C858: 100a8ded vstr     s0, [sp, #0x40]
0016C85C: 060a22ee vmul.f32 s0, s4, s12
0016C860: 111a8ded vstr     s2, [sp, #0x44]
0016C864: 181a9ded vldr     s2, [sp, #0x60]
0016C868: 192a9ded vldr     s4, [sp, #0x64]
0016C86C: 120a8ded vstr     s0, [sp, #0x48]
0016C870: 1e0a9ded vldr     s0, [sp, #0x78]
0016C874: 160000ea b        #0x16c8d4
0016C878: 3c0a9ded vldr     s0, [sp, #0xf0]
0016C87C: 3d1a9ded vldr     s2, [sp, #0xf4]
0016C880: 3e2a9ded vldr     s4, [sp, #0xf8]
0016C884: 403a9ded vldr     s6, [sp, #0x100]
0016C888: 414a9ded vldr     s8, [sp, #0x104]
0016C88C: 425a9ded vldr     s10, [sp, #0x108]
0016C890: 030a30ee vadd.f32 s0, s0, s6
0016C894: 006ab6ee vmov.f32 s12, #5.000000e-01
0016C898: 041a31ee vadd.f32 s2, s2, s8
0016C89C: 052a32ee vadd.f32 s4, s4, s10
0016C8A0: 323a9ded vldr     s6, [sp, #0xc8]
0016C8A4: 344a9ded vldr     s8, [sp, #0xd0]
0016C8A8: 355a9ded vldr     s10, [sp, #0xd4]
0016C8AC: 0000a0e3 mov      r0, #0
0016C8B0: 060a20ee vmul.f32 s0, s0, s12
0016C8B4: 061a21ee vmul.f32 s2, s2, s12
0016C8B8: 100a8ded vstr     s0, [sp, #0x40]
0016C8BC: 060a22ee vmul.f32 s0, s4, s12
0016C8C0: 111a8ded vstr     s2, [sp, #0x44]
0016C8C4: 301a9ded vldr     s2, [sp, #0xc0]
0016C8C8: 312a9ded vldr     s4, [sp, #0xc4]
0016C8CC: 120a8ded vstr     s0, [sp, #0x48]
0016C8D0: 360a9ded vldr     s0, [sp, #0xd8]
0016C8D4: 4c008de5 str      r0, [sp, #0x4c]
0016C8D8: 000a33ee vadd.f32 s0, s6, s0
0016C8DC: 052a32ee vadd.f32 s4, s4, s10
0016C8E0: 041a31ee vadd.f32 s2, s2, s8
0016C8E4: 060a20ee vmul.f32 s0, s0, s12
0016C8E8: 062a22ee vmul.f32 s4, s4, s12
0016C8EC: 061a21ee vmul.f32 s2, s2, s12
0016C8F0: 100a10ee vmov     r0, s0
0016C8F4: 101a12ee vmov     r1, s4
0016C8F8: 102a11ee vmov     r2, s2
0016C8FC: 30208de5 str      r2, [sp, #0x30]
0016C900: 34108de5 str      r1, [sp, #0x34]
0016C904: 38008de5 str      r0, [sp, #0x38]
0016C908: 0000a0e3 mov      r0, #0
0016C90C: 40108de2 add      r1, sp, #0x40
0016C910: 50308de2 add      r3, sp, #0x50
0016C914: 0520a0e1 mov      r2, r5
0016C918: 3c008de5 str      r0, [sp, #0x3c]
0016C91C: 30008de2 add      r0, sp, #0x30
0016C920: 00108de5 str      r1, [sp]
0016C924: 0410a0e1 mov      r1, r4
0016C928: 81008de9 stmib    sp, {r0, r7}
0016C92C: 2c009de5 ldr      r0, [sp, #0x2c]
0016C930: 0c008de5 str      r0, [sp, #0xc]
0016C934: 0600a0e1 mov      r0, r6
0016C938: 0a1000eb bl       #0x170968
0016C93C: 0c6094e5 ldr      r6, [r4, #0xc]
0016C940: 000056e3 cmp      r6, #0
0016C944: 0600000a beq      #0x16c964
0016C948: 000096e5 ldr      r0, [r6]
0016C94C: 0410a0e1 mov      r1, r4
0016C950: 0520a0e1 mov      r2, r5
0016C954: 0130a0e3 mov      r3, #1
0016C958: 947090e5 ldr      r7, [r0, #0x94]
0016C95C: 0600a0e1 mov      r0, r6
0016C960: 37ff2fe1 blx      r7
0016C964: 000055e3 cmp      r5, #0
0016C968: 0800000a beq      #0x16c990
0016C96C: 1030d4e5 ldrb     r3, [r4, #0x10]
0016C970: 000095e5 ldr      r0, [r5]
0016C974: 0410a0e1 mov      r1, r4
0016C978: 0620a0e1 mov      r2, r6
0016C97C: 040053e3 cmp      r3, #4
0016C980: 987090e5 ldr      r7, [r0, #0x98]
0016C984: 0500a0e1 mov      r0, r5
0016C988: 6e30d425 ldrbhs   r3, [r4, #0x6e]
0016C98C: 37ff2fe1 blx      r7
0016C990: f4050be3 movw     r0, #0xb5f4
0016C994: 0000d5e7 ldrb     r0, [r5, r0]
0016C998: 630050e3 cmp      r0, #0x63
0016C99C: 0600000a beq      #0x16c9bc
0016C9A0: 540050e3 cmp      r0, #0x54
0016C9A4: 0d00001a bne      #0x16c9e0
0016C9A8: f7050be3 movw     r0, #0xb5f7
0016C9AC: 0000d5e7 ldrb     r0, [r5, r0]
0016C9B0: 000050e3 cmp      r0, #0
0016C9B4: 0900001a bne      #0x16c9e0
0016C9B8: 030000ea b        #0x16c9cc
0016C9BC: f7050be3 movw     r0, #0xb5f7
0016C9C0: 0000d5e7 ldrb     r0, [r5, r0]
0016C9C4: 000050e3 cmp      r0, #0
0016C9C8: 0400000a beq      #0x16c9e0
0016C9CC: b500d4e5 ldrb     r0, [r4, #0xb5]
0016C9D0: 200080e3 orr      r0, r0, #0x20
0016C9D4: b500c4e5 strb     r0, [r4, #0xb5]
0016C9D8: 1cd04be2 sub      sp, fp, #0x1c
0016C9DC: f08fbde8 pop      {r4, r5, r6, r7, r8, sb, sl, fp, pc}
0016C9E0: 1cd04be2 sub      sp, fp, #0x1c
0016C9E4: f08fbde8 pop      {r4, r5, r6, r7, r8, sb, sl, fp, pc}
0016C9E8: f04f2de9 push     {r4, r5, r6, r7, r8, sb, sl, fp, lr}
0016C9EC: 1cb08de2 add      fp, sp, #0x1c
0016C9F0: ccd04de2 sub      sp, sp, #0xcc
0016C9F4: 1fd0c3e7 bfc      sp, #0, #4
0016C9F8: 0060a0e1 mov      r6, r0
0016C9FC: 280303e3 movw     r0, #0x3328
0016CA00: 0080a0e3 mov      r8, #0
0016CA04: 0140a0e1 mov      r4, r1
0016CA08: a0508de2 add      r5, sp, #0xa0
0016CA0C: 0c208de5 str      r2, [sp, #0xc]
0016CA10: 00a082e0 add      sl, r2, r0
0016CA14: 7c808de5 str      r8, [sp, #0x7c]
0016CA18: 4c808de5 str      r8, [sp, #0x4c]
0016CA1C: 8c808de5 str      r8, [sp, #0x8c]
0016CA20: 5c808de5 str      r8, [sp, #0x5c]
0016CA24: 3c808de5 str      r8, [sp, #0x3c]
0016CA28: 2c808de5 str      r8, [sp, #0x2c]
0016CA2C: 1c808de5 str      r8, [sp, #0x1c]
0016CA30: 000000ea b        #0x16ca38
0016CA34: 018088e2 add      r8, r8, #1
0016CA38: 840094e5 ldr      r0, [r4, #0x84]
0016CA3C: 0010a0e3 mov      r1, #0
0016CA40: 000050e3 cmp      r0, #0
0016CA44: 0600000a beq      #0x16ca64
0016CA48: 002090e5 ldr      r2, [r0]
0016CA4C: 881094e5 ldr      r1, [r4, #0x88]
0016CA50: 442092e5 ldr      r2, [r2, #0x44]
0016CA54: 32ff2fe1 blx      r2
0016CA58: 000050e3 cmp      r0, #0
0016CA5C: 0010a0e3 mov      r1, #0
0016CA60: 04109015 ldrne    r1, [r0, #4]
0016CA64: 010058e1 cmp      r8, r1
0016CA68: 2c01002a bhs      #0x16cf20
0016CA6C: 840094e5 ldr      r0, [r4, #0x84]
0016CA70: 000050e3 cmp      r0, #0
0016CA74: eeffff0a beq      #0x16ca34
0016CA78: 002090e5 ldr      r2, [r0]
0016CA7C: 881094e5 ldr      r1, [r4, #0x88]
0016CA80: 442092e5 ldr      r2, [r2, #0x44]
0016CA84: 32ff2fe1 blx      r2
0016CA88: 000050e3 cmp      r0, #0
0016CA8C: 04109015 ldrne    r1, [r0, #4]
0016CA90: 08005111 cmpne    r1, r8
0016CA94: e6ffff9a bls      #0x16ca34
0016CA98: 080090e5 ldr      r0, [r0, #8]
0016CA9C: 080190e7 ldr      r0, [r0, r8, lsl #2]
0016CAA0: 000050e3 cmp      r0, #0
0016CAA4: e2ffff0a beq      #0x16ca34
0016CAA8: 1c0094e5 ldr      r0, [r4, #0x1c]
0016CAAC: 0090a0e3 mov      sb, #0
0016CAB0: 000088e0 add      r0, r8, r0
0016CAB4: 3f0050e3 cmp      r0, #0x3f
0016CAB8: 4100008a bhi      #0x16cbc4
0016CABC: 801286e0 add      r1, r6, r0, lsl #5
0016CAC0: 300002e3 movw     r0, #0x2030
0016CAC4: 0000d1e7 ldrb     r0, [r1, r0]
0016CAC8: 030050e3 cmp      r0, #3
0016CACC: 1000000a beq      #0x16cb14
0016CAD0: 020050e3 cmp      r0, #2
0016CAD4: 2400000a beq      #0x16cb6c
0016CAD8: 010050e3 cmp      r0, #1
0016CADC: 3800001a bne      #0x16cbc4
0016CAE0: 342002e3 movw     r2, #0x2034
0016CAE4: 3c3002e3 movw     r3, #0x203c
0016CAE8: 387002e3 movw     r7, #0x2038
0016CAEC: 022091e7 ldr      r2, [r1, r2]
0016CAF0: bc208de5 str      r2, [sp, #0xbc]
0016CAF4: 812da0e3 mov      r2, #0x2040
0016CAF8: 022091e7 ldr      r2, [r1, r2]
0016CAFC: 033091e7 ldr      r3, [r1, r3]
0016CB00: 071091e7 ldr      r1, [r1, r7]
0016CB04: b0108de5 str      r1, [sp, #0xb0]
0016CB08: b4308de5 str      r3, [sp, #0xb4]
0016CB0C: b8208de5 str      r2, [sp, #0xb8]
0016CB10: 2a0000ea b        #0x16cbc0
0016CB14: 342002e3 movw     r2, #0x2034
0016CB18: 387002e3 movw     r7, #0x2038
0016CB1C: 022091e7 ldr      r2, [r1, r2]
0016CB20: 60208de5 str      r2, [sp, #0x60]
0016CB24: 812da0e3 mov      r2, #0x2040
0016CB28: 02c091e7 ldr      ip, [r1, r2]
0016CB2C: 3c2002e3 movw     r2, #0x203c
0016CB30: 077091e7 ldr      r7, [r1, r7]
0016CB34: 023091e7 ldr      r3, [r1, r2]
0016CB38: 4c2002e3 movw     r2, #0x204c
0016CB3C: 40708de5 str      r7, [sp, #0x40]
0016CB40: 447002e3 movw     r7, #0x2044
0016CB44: 44308de5 str      r3, [sp, #0x44]
0016CB48: 48c08de5 str      ip, [sp, #0x48]
0016CB4C: 483002e3 movw     r3, #0x2048
0016CB50: 022091e7 ldr      r2, [r1, r2]
0016CB54: 033091e7 ldr      r3, [r1, r3]
0016CB58: 071091e7 ldr      r1, [r1, r7]
0016CB5C: 50108de5 str      r1, [sp, #0x50]
0016CB60: 54308de5 str      r3, [sp, #0x54]
0016CB64: 58208de5 str      r2, [sp, #0x58]
0016CB68: 140000ea b        #0x16cbc0
0016CB6C: 342002e3 movw     r2, #0x2034
0016CB70: 387002e3 movw     r7, #0x2038
0016CB74: 022091e7 ldr      r2, [r1, r2]
0016CB78: 90208de5 str      r2, [sp, #0x90]
0016CB7C: 812da0e3 mov      r2, #0x2040
0016CB80: 02c091e7 ldr      ip, [r1, r2]
0016CB84: 3c2002e3 movw     r2, #0x203c
0016CB88: 077091e7 ldr      r7, [r1, r7]
0016CB8C: 023091e7 ldr      r3, [r1, r2]
0016CB90: 4c2002e3 movw     r2, #0x204c
0016CB94: 70708de5 str      r7, [sp, #0x70]
0016CB98: 447002e3 movw     r7, #0x2044
0016CB9C: 74308de5 str      r3, [sp, #0x74]