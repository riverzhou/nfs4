float *__usercall sub_5268B0@<eax>(int a1@<eax>, int a2@<edx>, int a3@<ebx>, float *a4@<esi>)
{
  double v5; // st6
  double v6; // st6
  float *v8; // edi
  _BYTE v10[80]; // [esp+0h] [ebp-22h] BYREF
  float v11; // [esp+50h] [ebp+2Eh] BYREF
  float v12; // [esp+54h] [ebp+32h]
  float v13; // [esp+58h] [ebp+36h]
  float v14; // [esp+5Ch] [ebp+3Ah]
  float v15; // [esp+60h] [ebp+3Eh]
  float v16; // [esp+64h] [ebp+42h]
  float v17; // [esp+6Ch] [ebp+4Ah]
  float v18; // [esp+70h] [ebp+4Eh]
  float v19; // [esp+74h] [ebp+52h]
  float v20; // [esp+78h] [ebp+56h]
  float v21; // [esp+7Ch] [ebp+5Ah]
  float v22; // [esp+80h] [ebp+5Eh]
  float v23; // [esp+84h] [ebp+62h]
  float v24; // [esp+88h] [ebp+66h]
  int v25; // [esp+8Ch] [ebp+6Ah]
  int v26; // [esp+90h] [ebp+6Eh]
  float v27; // [esp+94h] [ebp+72h]
  float v28; // [esp+98h] [ebp+76h]
  int v29; // [esp+9Ch] [ebp+7Ah]
  float *v30; // [esp+A0h] [ebp+7Eh]

  v30 = a4;
  v29 = a1;
  v26 = a2;
  v25 = a3;
  v27 = 0.0;
  v28 = 0.0;
  v14 = *(float *)(dword_64F1A4 + 84 * a1);
  v15 = *(float *)(dword_64F1A4 + 84 * a1 + 4);
  v16 = *(float *)(dword_64F1A4 + 84 * a1 + 8);
  v19 = *(float *)(dword_64F1A4 + 84 * a1 + 36);
  v20 = *(float *)(dword_64F1A4 + 84 * a1 + 40);
  v21 = *(float *)(dword_64F1A4 + 84 * a1 + 44);
  v27 = sub_5266D0(a1, a2);
  v24 = v21 * v27;
  v23 = v20 * v27;
  v22 = v19 * v27;
  __asm { ffree   st }
  v13 = v16 + v24;
  v12 = v15 + v23;
  v11 = v14 + v22;
  v28 = ((double)*(int *)(dword_64F1A4 + 84 * v29 + 68) * *(float *)(dword_64F1A4 + 84 * v29 + 56)
       + (double)*(int *)(dword_64F1A4 + 84 * v29 + 72) * *(float *)(dword_64F1A4 + 84 * v29 + 60))
      * flt_59EEB1;
  if ( a3 != 0 )
    v5 = v28;
  else
    v5 = -v28;
  v6 = v5 * flt_59EEB5;
  v24 = v21 * v6;
  v23 = v20 * v6;
  v22 = v19 * v6;
  __asm { ffree   st }
  v13 = v13 + v24;
  v12 = v12 + v23;
  v11 = v11 + v22;
  sub_439830((int)v10, (int)&v11, v29);
  v17 = v12;
  v18 = v13;
  v8 = v30;
  *v30 = v11;
  *++v8 = v17;
  v8[1] = v18;
  return v30;
}
