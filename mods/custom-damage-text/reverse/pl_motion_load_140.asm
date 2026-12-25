00070880: 0020a0e3 mov      r2, #0
00070884: dd9a23eb bl       #0x957400
00070888: 041095e5 ldr      r1, [r5, #4]
0007088C: 000051e3 cmp      r1, #0
00070890: 0200000a beq      #0x708a0
00070894: 0400a0e1 mov      r0, r4
00070898: 0120a0e3 mov      r2, #1
0007089C: d79a23eb bl       #0x957400
000708A0: 081095e5 ldr      r1, [r5, #8]
000708A4: 000051e3 cmp      r1, #0
000708A8: 0200000a beq      #0x708b8
000708AC: 0400a0e1 mov      r0, r4
000708B0: 0220a0e3 mov      r2, #2
000708B4: d19a23eb bl       #0x957400
000708B8: 0c1095e5 ldr      r1, [r5, #0xc]
000708BC: 000051e3 cmp      r1, #0
000708C0: 0200000a beq      #0x708d0
000708C4: 0400a0e1 mov      r0, r4
000708C8: 0320a0e3 mov      r2, #3
000708CC: cb9a23eb bl       #0x957400
000708D0: 101095e5 ldr      r1, [r5, #0x10]
000708D4: 000051e3 cmp      r1, #0
000708D8: 0200000a beq      #0x708e8
000708DC: 0400a0e1 mov      r0, r4
000708E0: 0420a0e3 mov      r2, #4
000708E4: c59a23eb bl       #0x957400
000708E8: 141095e5 ldr      r1, [r5, #0x14]
000708EC: 000051e3 cmp      r1, #0
000708F0: 0200000a beq      #0x70900
000708F4: 0400a0e1 mov      r0, r4
000708F8: 0520a0e3 mov      r2, #5
000708FC: bf9a23eb bl       #0x957400
00070900: 181095e5 ldr      r1, [r5, #0x18]
00070904: 000051e3 cmp      r1, #0
00070908: 3088bd08 popeq    {r4, r5, fp, pc}
0007090C: 0400a0e1 mov      r0, r4
00070910: 0920a0e3 mov      r2, #9
00070914: 3048bde8 pop      {r4, r5, fp, lr}
00070918: b89a23ea b        #0x957400
0007091C: f82507e3 movw     r2, #0x75f8
00070920: 021080e7 str      r1, [r0, r2]
00070924: 0100a0e1 mov      r0, r1
00070928: 465b20ea b        #0x887648
0007092C: 70402de9 push     {r4, r5, r6, lr}
00070930: 0150a0e1 mov      r5, r1
00070934: 0010a0e1 mov      r1, r0
00070938: 1c0101e3 movw     r0, #0x111c
0007093C: 0240a0e1 mov      r4, r2
00070940: 006081e0 add      r6, r1, r0
00070944: 0600a0e1 mov      r0, r6
00070948: 969711eb bl       #0x4d67a8
0007094C: 18009fe5 ldr      r0, [pc, #0x18]
00070950: 0510a0e1 mov      r1, r5
00070954: 0420a0e1 mov      r2, r4
00070958: 0630a0e1 mov      r3, r6
0007095C: 00009fe7 ldr      r0, [pc, r0]
00070960: 000090e5 ldr      r0, [r0]
00070964: 7040bde8 pop      {r4, r5, r6, lr}
00070968: 30e811ea b        #0x4eaa30
0007096C: 7c827c01 cmneq    ip, ip, ror r2
00070970: 30482de9 push     {r4, r5, fp, lr}
00070974: 0050a0e1 mov      r5, r0
00070978: 640301e3 movw     r0, #0x1364
0007097C: 0240a0e1 mov      r4, r2
00070980: 001085e7 str      r1, [r5, r0]
00070984: 0100a0e1 mov      r0, r1
00070988: 2e5b20eb bl       #0x887648
0007098C: 28060be3 movw     r0, #0xb628
00070990: 004085e7 str      r4, [r5, r0]
00070994: 0400a0e1 mov      r0, r4
00070998: 3048bde8 pop      {r4, r5, fp, lr}
0007099C: 295b20ea b        #0x887648
000709A0: d42507e3 movw     r2, #0x75d4
000709A4: 021080e7 str      r1, [r0, r2]
000709A8: 0100a0e1 mov      r0, r1
000709AC: 255b20ea b        #0x887648
000709B0: d82507e3 movw     r2, #0x75d8
000709B4: 021080e7 str      r1, [r0, r2]
000709B8: 0100a0e1 mov      r0, r1
000709BC: 215b20ea b        #0x887648
000709C0: dc2507e3 movw     r2, #0x75dc
000709C4: 021080e7 str      r1, [r0, r2]
000709C8: 0100a0e1 mov      r0, r1
000709CC: 1d5b20ea b        #0x887648
000709D0: e02507e3 movw     r2, #0x75e0
000709D4: 021080e7 str      r1, [r0, r2]
000709D8: 0100a0e1 mov      r0, r1
000709DC: 195b20ea b        #0x887648
000709E0: cc2507e3 movw     r2, #0x75cc
000709E4: 021080e7 str      r1, [r0, r2]
000709E8: 0100a0e1 mov      r0, r1
000709EC: 155b20ea b        #0x887648
000709F0: d02507e3 movw     r2, #0x75d0
000709F4: 021080e7 str      r1, [r0, r2]
000709F8: 0100a0e1 mov      r0, r1
000709FC: 115b20ea b        #0x887648
00070A00: e42507e3 movw     r2, #0x75e4
00070A04: 021080e7 str      r1, [r0, r2]
00070A08: 0100a0e1 mov      r0, r1
00070A0C: 0d5b20ea b        #0x887648
00070A10: 001090e5 ldr      r1, [r0]
00070A14: 5c1191e5 ldr      r1, [r1, #0x15c]
00070A18: 11ff2fe1 bx       r1
00070A1C: 30482de9 push     {r4, r5, fp, lr}
00070A20: 0050a0e1 mov      r5, r0
00070A24: e80507e3 movw     r0, #0x75e8
00070A28: 0240a0e1 mov      r4, r2
00070A2C: 001085e7 str      r1, [r5, r0]
00070A30: 0100a0e1 mov      r0, r1
00070A34: 035b20eb bl       #0x887648
00070A38: ec0507e3 movw     r0, #0x75ec
00070A3C: 004085e7 str      r4, [r5, r0]
00070A40: 0400a0e1 mov      r0, r4
00070A44: 3048bde8 pop      {r4, r5, fp, lr}
00070A48: fe5a20ea b        #0x887648
00070A4C: f02507e3 movw     r2, #0x75f0
00070A50: 021080e7 str      r1, [r0, r2]
00070A54: 0100a0e1 mov      r0, r1
00070A58: fa5a20ea b        #0x887648
00070A5C: f42507e3 movw     r2, #0x75f4
00070A60: 021080e7 str      r1, [r0, r2]
00070A64: 0100a0e1 mov      r0, r1
00070A68: f65a20ea b        #0x887648
00070A6C: f0412de9 push     {r4, r5, r6, r7, r8, lr}
00070A70: 0150a0e1 mov      r5, r1
00070A74: 0040a0e1 mov      r4, r0
00070A78: fc1507e3 movw     r1, #0x75fc
00070A7C: 000095e5 ldr      r0, [r5]
00070A80: 0470a0e1 mov      r7, r4
00070A84: 0100a7e7 str      r0, [r7, r1]!
00070A88: 000050e3 cmp      r0, #0
00070A8C: 2e00000a beq      #0x70b4c
00070A90: ec5a20eb bl       #0x887648
00070A94: f7050be3 movw     r0, #0xb5f7
00070A98: 0000d4e7 ldrb     r0, [r4, r0]
00070A9C: 000050e3 cmp      r0, #0
00070AA0: 2900001a bne      #0x70b4c
00070AA4: 000094e5 ldr      r0, [r4]
00070AA8: 9c1090e5 ldr      r1, [r0, #0x9c]
00070AAC: 0400a0e1 mov      r0, r4
00070AB0: 31ff2fe1 blx      r1
00070AB4: 000050e3 cmp      r0, #0
00070AB8: 2300000a beq      #0x70b4c
00070ABC: 180607e3 movw     r0, #0x7618
00070AC0: 0460a0e1 mov      r6, r4
00070AC4: 008097e5 ldr      r8, [r7]
00070AC8: 000096e6 ldr      r0, [r6], r0
00070ACC: 9c1090e5 ldr      r1, [r0, #0x9c]
00070AD0: 0400a0e1 mov      r0, r4
00070AD4: 31ff2fe1 blx      r1
00070AD8: 0010a0e1 mov      r1, r0
00070ADC: 0800a0e1 mov      r0, r8
00070AE0: 0120a0e3 mov      r2, #1
00070AE4: beb518eb bl       #0x69e1e4
00070AE8: 000086e5 str      r0, [r6]
00070AEC: 1c0607e3 movw     r0, #0x761c
00070AF0: 0460a0e1 mov      r6, r4
00070AF4: 000096e6 ldr      r0, [r6], r0
00070AF8: 008097e5 ldr      r8, [r7]
00070AFC: 9c1090e5 ldr      r1, [r0, #0x9c]
00070B00: 0400a0e1 mov      r0, r4
00070B04: 31ff2fe1 blx      r1
00070B08: 0010a0e1 mov      r1, r0
00070B0C: 0800a0e1 mov      r0, r8
00070B10: 0220a0e3 mov      r2, #2
00070B14: b2b518eb bl       #0x69e1e4
00070B18: 000086e5 str      r0, [r6]
00070B1C: 200607e3 movw     r0, #0x7620