int __userpurge sub_43B500@<eax>(_DWORD *a1@<eax>, float *a2@<edx>, float a3, float a4, float a5)
{
  char v5; // al
  int result; // eax
  char v7; // al
  float *v8; // edi
  float *v9; // esi
  _DWORD *v10; // edi
  _DWORD *v11; // esi
  float *v12; // edi
  _DWORD v13[20]; // [esp+0h] [ebp-16h] BYREF
  float v14; // [esp+50h] [ebp+3Ah]
  float v15; // [esp+54h] [ebp+3Eh]
  float v16; // [esp+58h] [ebp+42h]
  float v17; // [esp+5Ch] [ebp+46h] BYREF
  float v18; // [esp+60h] [ebp+4Ah]
  float v19; // [esp+64h] [ebp+4Eh]
  float v20; // [esp+68h] [ebp+52h]
  float v21; // [esp+6Ch] [ebp+56h]
  float v22; // [esp+70h] [ebp+5Ah]
  float v23; // [esp+74h] [ebp+5Eh] BYREF
  float v24; // [esp+78h] [ebp+62h]
  float v25; // [esp+7Ch] [ebp+66h]
  float *v26; // [esp+80h] [ebp+6Ah]
  int v27; // [esp+84h] [ebp+6Eh]
  _DWORD *v28; // [esp+88h] [ebp+72h]
  int i; // [esp+8Ch] [ebp+76h]
  int v30; // [esp+90h] [ebp+7Ah]

  v28 = a1;
  v26 = a2;
  if ( a1[46] != 0 )
    v5 = *(_BYTE *)(v28[47] + 8);
  else
    v5 = 1;
  v27 = v5 & 0x1F;
  v20 = a3;
  v21 = a4;
  v22 = a5;
  v17 = *v26;
  v18 = v26[1];
  v19 = v26[2];
  v23 = *v26;
  v24 = v26[1];
  v25 = v26[2];
  qmemcpy(v13, v28 + 30, sizeof(v13));
  if ( v28[49] != 0 )
  {
    if ( v28[49] == 2 )
    {
      result = *(int *)(dword_64F1A4 + 84 * *(_DWORD *)(v28[1] + 248) + 62) >> 16;
      if ( result >= 0 )
        return result;
    }
    if ( v28[49] == 8 )
    {
      result = *(int *)(dword_64F1A4 + 84 * *(_DWORD *)(v28[1] + 248) + 64) >> 16;
      if ( result >= 0 )
        return result;
    }
  }
  else
  {
    result = (int)v28;
    if ( v28[46] != 0 && v27 != 0 && v27 != 14 )
      return result;
  }
  for ( i = 10; i != 0; --i )
  {
    v14 = v23;
    v15 = v24;
    v16 = v25;
    v23 = (v17 + v20) * flt_592A2D;
    v24 = (v18 + v21) * flt_592A2D;
    v25 = flt_592A2D * (v19 + v22);
    sub_439FE0((int)&v23, (int)v13);
    v30 = v13[19];
    if ( v13[19] == 0 )
    {
      if ( v13[16] != 0 )
        v7 = *(_BYTE *)(v13[17] + 8);
      else
        v7 = 1;
      v27 = v7 & 0x1F;
    }
    if ( v30 == 0 && v27 != 0 && v27 != 14 && v13[16] != 0 )
    {
      v20 = v23;
      v21 = v24;
      v22 = v25;
      v17 = v14;
      v18 = v15;
      v19 = v16;
      v8 = &v23;
      v9 = &v17;
    }
    else
    {
      v8 = &v17;
      v9 = &v23;
    }
    *v8 = *v9;
    v11 = v9 + 1;
    v10 = v8 + 1;
    *v10 = *v11;
    v10[1] = v11[1];
  }
  v12 = v26;
  *v26 = v20;
  *++v12 = v21;
  v12[1] = v22;
  return sub_43AEA0((int)v28, (int)v26);
}
