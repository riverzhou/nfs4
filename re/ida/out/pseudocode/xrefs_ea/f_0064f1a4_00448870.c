int __userpurge sub_448870@<eax>(int a1@<eax>, int a2@<edx>, float a3, int a4, float a5)
{
  int result; // eax
  int v6; // eax
  int v7; // eax
  int v8; // eax
  int v9; // eax
  float *v10; // esi
  _BYTE v13[40]; // [esp+4h] [ebp-36h] BYREF
  float v14; // [esp+2Ch] [ebp-Eh]
  int v15; // [esp+44h] [ebp+Ah]
  int v16; // [esp+48h] [ebp+Eh]
  float v17[3]; // [esp+54h] [ebp+1Ah] BYREF
  float v18; // [esp+60h] [ebp+26h]
  float v19; // [esp+64h] [ebp+2Ah]
  float v20; // [esp+68h] [ebp+2Eh]
  float v21; // [esp+6Ch] [ebp+32h]
  float v22; // [esp+70h] [ebp+36h]
  float v23; // [esp+74h] [ebp+3Ah]
  float v24; // [esp+78h] [ebp+3Eh]
  float v25; // [esp+7Ch] [ebp+42h]
  float v26; // [esp+80h] [ebp+46h]
  int v27; // [esp+84h] [ebp+4Ah]
  int v28; // [esp+88h] [ebp+4Eh]
  int v29; // [esp+8Ch] [ebp+52h]
  int v30; // [esp+90h] [ebp+56h]
  int i; // [esp+94h] [ebp+5Ah]
  int v32; // [esp+98h] [ebp+5Eh]
  int v33; // [esp+9Ch] [ebp+62h]
  char *v34; // [esp+A0h] [ebp+66h]
  int v35; // [esp+A4h] [ebp+6Ah]
  int v36; // [esp+A8h] [ebp+6Eh]
  int v37; // [esp+ACh] [ebp+72h]

  v27 = a1;
  v28 = a2;
  v30 = 0;
  v29 = sub_41CCE0(a2, a3);
  result = sub_41CC00(v28, v29);
  if ( result != 0 )
  {
    for ( i = 0; i < dword_661A60; ++i )
    {
      v32 = dword_661A88[i];
      v37 = *(_DWORD *)(v32 + 248);
      v33 = *(_DWORD *)(v32 + 1476);
      if ( v32 != v27 && *(_BYTE *)(v32 + 4) != 0 && (v33 == v29 || v33 - 1 == v29 || v33 + 1 == v29) )
      {
        if ( v28 == v37 )
          return v37 ^ v28;
        v6 = v37 - 1;
        if ( v37 - 1 < 0 )
          v6 += dword_65A9D0;
        if ( v6 == v28 )
          return v28 ^ v6;
        v7 = v37 + 1;
        if ( v37 + 1 >= dword_65A9D0 )
          v7 -= dword_65A9D0;
        if ( v7 == v28 )
          return v28 ^ v7;
      }
    }
    for ( i = 0; i < dword_5E05B0; ++i )
    {
      v34 = (char *)&unk_5CF3B0 + 548 * i;
      v35 = *((_DWORD *)v34 + 62);
      v36 = sub_41CCE0(*((_DWORD *)v34 + 62), *((float *)v34 + 104));
      if ( v36 == v29 || v36 - 1 == v29 || v36 + 1 == v29 )
      {
        if ( v28 == v35 )
          return v35 ^ v28;
        v8 = v35 - 1;
        if ( v35 - 1 < 0 )
          v8 += dword_65A9D0;
        if ( v8 == v28 )
          return v28 ^ v8;
        v9 = v35 + 1;
        if ( v35 + 1 >= dword_65A9D0 )
          v9 -= dword_65A9D0;
        if ( v9 == v28 )
          return v28 ^ v9;
      }
    }
    v10 = (float *)(84 * v28 + dword_64F1A4);
    v21 = *v10++;
    v22 = *v10;
    v23 = v10[1];
    v24 = *(float *)(dword_64F1A4 + 84 * v28 + 36);
    v25 = *(float *)(dword_64F1A4 + 84 * v28 + 40);
    v26 = *(float *)(dword_64F1A4 + 84 * v28 + 44);
    v18 = *(float *)(dword_64F1A4 + 84 * v28 + 24);
    v19 = *(float *)(dword_64F1A4 + 84 * v28 + 28);
    v20 = *(float *)(dword_64F1A4 + 84 * v28 + 32);
    v26 = v26 * a3;
    v25 = v25 * a3;
    v24 = v24 * a3;
    __asm { ffree   st }
    v20 = v20 * a5;
    v19 = v19 * a5;
    v18 = v18 * a5;
    __asm { ffree   st }
    v17[0] = v24 + v18 + v21;
    v17[1] = v25 + v19 + v22;
    v17[2] = v26 + v20 + v23;
    sub_439830((int)v13, (int)v17, v28);
    result = v15;
    if ( v15 != 0 )
    {
      v30 = *(unsigned __int8 *)(v16 + 8);
      return (v30 & 0x40) == 0 && (v30 & 0x80) == 0 && (v30 & 0x1F) != 0 && (v30 & 0x1F) != 0xE && v14 >= dbl_59311D;
    }
  }
  return result;
}
