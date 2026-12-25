; hooked at main+0x170968; function start main+0x170968; detour plugin+0xEA0; ARM mode
00170968: f0 41 2d e9 push       {r4, r5, r6, r7, r8, lr}
0017096C: 10 d0 4d e2 sub        sp, sp, #0x10
00170970: 02 50 a0 e1 mov        r5, r2
00170974: 00 70 a0 e1 mov        r7, r0
00170978: 03 80 a0 e1 mov        r8, r3
0017097C: 01 60 a0 e1 mov        r6, r1
00170980: 05 00 a0 e1 mov        r0, r5
00170984: 47 42 fc eb bl         #0x812a8
00170988: 30 10 9d e5 ldr        r1, [sp, #0x30]
0017098C: 2c 20 9d e5 ldr        r2, [sp, #0x2c]
00170990: 28 30 9d e5 ldr        r3, [sp, #0x28]
00170994: 01 00 50 e3 cmp        r0, #1
00170998: 0a 00 00 1a bne        #0x1709c8
0017099C: 3a 00 d6 e5 ldrb       r0, [r6, #0x3a]
001709A0: 08 40 40 e2 sub        r4, r0, #8
001709A4: 02 00 54 e3 cmp        r4, #2
001709A8: 06 00 00 3a blo        #0x1709c8
001709AC: 45 00 50 e3 cmp        r0, #0x45
001709B0: 04 00 00 0a beq        #0x1709c8
001709B4: 41 00 d6 e5 ldrb       r0, [r6, #0x41]
001709B8: 01 00 10 e3 tst        r0, #1
001709BC: 49 00 d6 05 ldrbeq     r0, [r6, #0x49]
001709C0: 04 00 10 03 tsteq      r0, #4
001709C4: 3a 00 00 0a beq        #0x170ab4
001709C8: 6d 00 d6 e5 ldrb       r0, [r6, #0x6d]
001709CC: 04 00 50 e3 cmp        r0, #4
001709D0: 0c 00 00 0a beq        #0x170a08
001709D4: 02 00 50 e3 cmp        r0, #2
001709D8: 11 00 00 0a beq        #0x170a24
001709DC: 01 00 50 e3 cmp        r0, #1
001709E0: 16 00 00 1a bne        #0x170a40
001709E4: 10 00 d6 e5 ldrb       r0, [r6, #0x10]
001709E8: 00 00 50 e3 cmp        r0, #0
001709EC: 1d 00 00 0a beq        #0x170a68
001709F0: 6e 00 d6 e5 ldrb       r0, [r6, #0x6e]
001709F4: 00 00 50 e3 cmp        r0, #0
001709F8: 10 d0 8d 12 addne      sp, sp, #0x10
001709FC: f0 81 bd 18 popne      {r4, r5, r6, r7, r8, pc}
00170A00: 70 00 86 e2 add        r0, r6, #0x70
00170A04: 18 00 00 ea b          #0x170a6c
00170A08: 07 00 a0 e1 mov        r0, r7
00170A0C: 06 10 a0 e1 mov        r1, r6
00170A10: 05 20 a0 e1 mov        r2, r5
00170A14: 08 30 a0 e1 mov        r3, r8
00170A18: 10 d0 8d e2 add        sp, sp, #0x10
00170A1C: f0 41 bd e8 pop        {r4, r5, r6, r7, r8, lr}
00170A20: 79 10 00 ea b          #0x174c0c
00170A24: 07 00 a0 e1 mov        r0, r7
00170A28: 06 10 a0 e1 mov        r1, r6
00170A2C: 05 20 a0 e1 mov        r2, r5
00170A30: 08 30 a0 e1 mov        r3, r8
00170A34: 10 d0 8d e2 add        sp, sp, #0x10
00170A38: f0 41 bd e8 pop        {r4, r5, r6, r7, r8, lr}
00170A3C: 6b 08 00 ea b          #0x172bf0
00170A40: 00 30 8d e5 str        r3, [sp]
00170A44: 04 20 8d e5 str        r2, [sp, #4]
00170A48: 08 10 8d e5 str        r1, [sp, #8]
00170A4C: 07 00 a0 e1 mov        r0, r7
00170A50: 06 10 a0 e1 mov        r1, r6
00170A54: 05 20 a0 e1 mov        r2, r5
00170A58: 08 30 a0 e1 mov        r3, r8
00170A5C: 3b 02 00 eb bl         #0x171350
00170A60: 10 d0 8d e2 add        sp, sp, #0x10
00170A64: f0 81 bd e8 pop        {r4, r5, r6, r7, r8, pc}
