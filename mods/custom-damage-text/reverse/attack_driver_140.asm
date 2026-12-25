0016B15C: f04f2de9 push     {r4, r5, r6, r7, r8, sb, sl, fp, lr}
0016B160: 0cd04de2 sub      sp, sp, #0xc
0016B164: 0040a0e1 mov      r4, r0
0016B168: 271d00eb bl       #0x17260c
0016B16C: 200002e3 movw     r0, #0x2020
0016B170: 08408de5 str      r4, [sp, #8]
0016B174: 005094e7 ldr      r5, [r4, r0]
0016B178: 000055e3 cmp      r5, #0
0016B17C: a701000a beq      #0x16b820
0016B180: 08109de5 ldr      r1, [sp, #8]
0016B184: 240002e3 movw     r0, #0x2024
0016B188: f9950be3 movw     sb, #0xb5f9
0016B18C: e48103e3 movw     r8, #0x31e4
0016B190: 000081e0 add      r0, r1, r0
0016B194: 04008de5 str      r0, [sp, #4]
0016B198: 10079fe5 ldr      r0, [pc, #0x710]
0016B19C: 00a09fe7 ldr      sl, [pc, r0]
0016B1A0: 0c079fe5 ldr      r0, [pc, #0x70c]
0016B1A4: 00b09fe7 ldr      fp, [pc, r0]
0016B1A8: 08079fe5 ldr      r0, [pc, #0x708]
0016B1AC: 00409fe7 ldr      r4, [pc, r0]
0016B1B0: 0500a0e1 mov      r0, r5
0016B1B4: 5bf8ffeb bl       #0x169328
0016B1B8: 010050e3 cmp      r0, #1
0016B1BC: 9401001a bne      #0x16b814
0016B1C0: 0060a0e3 mov      r6, #0
0016B1C4: 0b0000ea b        #0x16b1f8
0016B1C8: 0700a0e1 mov      r0, r7
0016B1CC: 772c06eb bl       #0x2f63b0
0016B1D0: 000050e3 cmp      r0, #0
0016B1D4: 8100001a bne      #0x16b3e0
0016B1D8: 840000ea b        #0x16b3f0
0016B1DC: 000097e5 ldr      r0, [r7]
0016B1E0: 701290e5 ldr      r1, [r0, #0x270]
0016B1E4: 0700a0e1 mov      r0, r7
0016B1E8: 31ff2fe1 blx      r1
0016B1EC: 000050e3 cmp      r0, #0
0016B1F0: 7400000a beq      #0x16b3c8
0016B1F4: 7d0000ea b        #0x16b3f0
0016B1F8: 00009ae5 ldr      r0, [sl]
0016B1FC: 0610a0e1 mov      r1, r6
0016B200: 502d04eb bl       #0x276748
0016B204: 0070a0e1 mov      r7, r0
0016B208: 000057e3 cmp      r7, #0
0016B20C: 7700000a beq      #0x16b3f0
0016B210: 000097e5 ldr      r0, [r7]
0016B214: 881090e5 ldr      r1, [r0, #0x88]
0016B218: 0700a0e1 mov      r0, r7
0016B21C: 31ff2fe1 blx      r1
0016B220: 010050e3 cmp      r0, #1
0016B224: 7100001a bne      #0x16b3f0
0016B228: 0700a0e1 mov      r0, r7
0016B22C: 70ed04eb bl       #0x2a67f4
0016B230: 000050e3 cmp      r0, #0
0016B234: 6d00001a bne      #0x16b3f0
0016B238: 3a00d5e5 ldrb     r0, [r5, #0x3a]
0016B23C: 410050e3 cmp      r0, #0x41
0016B240: 0300000a beq      #0x16b254
0016B244: e00103e3 movw     r0, #0x31e0
0016B248: 0000d7e7 ldrb     r0, [r7, r0]
0016B24C: 000050e3 cmp      r0, #0
0016B250: 6600001a bne      #0x16b3f0
0016B254: b423d5e1 ldrh     r2, [r5, #0x34]
0016B258: 081087e0 add      r1, r7, r8
0016B25C: fa0100eb bl       #0x16ba4c
0016B260: 000050e3 cmp      r0, #0
0016B264: 6100001a bne      #0x16b3f0
0016B268: 540001e3 movw     r0, #0x1054
0016B26C: 0710d5e5 ldrb     r1, [r5, #7]
0016B270: 0000d7e7 ldrb     r0, [r7, r0]
0016B274: 000051e1 cmp      r1, r0
0016B278: 5c00001a bne      #0x16b3f0
0016B27C: 0800d5e5 ldrb     r0, [r5, #8]
0016B280: 010010e3 tst      r0, #1
0016B284: 5900000a beq      #0x16b3f0
0016B288: 0500a0e1 mov      r0, r5
0016B28C: 0710a0e1 mov      r1, r7
0016B290: 2ef8ffeb bl       #0x169350
0016B294: 000050e3 cmp      r0, #0
0016B298: 5400001a bne      #0x16b3f0
0016B29C: 0500a0e1 mov      r0, r5
0016B2A0: 0710a0e1 mov      r1, r7
0016B2A4: 73f9ffeb bl       #0x169878
0016B2A8: 010050e3 cmp      r0, #1
0016B2AC: 4f00001a bne      #0x16b3f0
0016B2B0: 3a00d5e5 ldrb     r0, [r5, #0x3a]
0016B2B4: 080040e2 sub      r0, r0, #8
0016B2B8: 3d0050e3 cmp      r0, #0x3d
0016B2BC: c6ffff8a bhi      #0x16b1dc
0016B2C0: 0001a0e1 lsl      r0, r0, #2
0016B2C4: 04108fe2 add      r1, pc, #4
0016B2C8: 010090e7 ldr      r0, [r0, r1]
0016B2CC: 01f080e0 add      pc, r0, r1
0016B2D0: 20010000 andeq    r0, r0, r0, lsr #2
0016B2D4: 20010000 andeq    r0, r0, r0, lsr #2