int sub_4DC260()
{
  int v0; // ebx
  int v1; // ecx
  _DWORD *v2; // edi
  int v3; // ecx
  int result; // eax
  double v5; // st7
  int v6; // ecx
  char v7[8]; // [esp+4h] [ebp-4Ch] BYREF
  int v8; // [esp+Ch] [ebp-44h]
  int v9; // [esp+14h] [ebp-3Ch] BYREF
  int v10; // [esp+18h] [ebp-38h]
  int v11; // [esp+1Ch] [ebp-34h]
  int v12; // [esp+20h] [ebp-30h]
  int j; // [esp+24h] [ebp-2Ch]
  int v14; // [esp+28h] [ebp-28h]
  int i; // [esp+2Ch] [ebp-24h]
  float v16; // [esp+30h] [ebp-20h]
  int *v17; // [esp+34h] [ebp-1Ch]
  int v18; // [esp+38h] [ebp-18h]
  float v19; // [esp+3Ch] [ebp-14h]
  float v20; // [esp+40h] [ebp-10h]
  float v21; // [esp+44h] [ebp-Ch]
  float v22; // [esp+48h] [ebp-8h]
  float v23; // [esp+4Ch] [ebp-4h]

  v20 = 3.4028235e38;
  v21 = COERCE_FLOAT(&unk_800000);
  v23 = 3.4028235e38;
  v19 = COERCE_FLOAT(&unk_800000);
  v16 = COERCE_FLOAT(&unk_800000);
  sub_4EC610();
  v17 = &dword_7C3DB0;
  if ( dword_7C3DB0 >= 1065353216 )
  {
    if ( *v17 > 1082130432 )
      *v17 = 1082130432;
  }
  else
  {
    *v17 = 1065353216;
  }
  if ( dword_7C4BEC == 1 )
  {
    v17 = &dword_7C3E10;
    if ( dword_7C3E10 >= 1065353216 )
    {
      if ( *v17 > 1082130432 )
        *v17 = 1082130432;
    }
    else
    {
      *v17 = 1065353216;
    }
    v17 = &dword_7C3E70;
    if ( dword_7C3E70 >= 1065353216 )
    {
      if ( *v17 > 1082130432 )
        *v17 = 1082130432;
    }
    else
    {
      *v17 = 1065353216;
    }
  }
  i = 0;
  dword_81153C = 0;
  while ( i < dword_65A9D0 )
  {
    v0 = dword_64F1A4;
    v14 = *(int *)(dword_64F1A4 + 84 * i);
    v1 = dword_81153C;
    dword_810D3C[2 * dword_81153C] = v14;
    v18 = *(int *)(v0 + 84 * i + 8);
    dword_810D40[2 * v1] = v18;
    if ( *(float *)&v14 < (double)v20 )
      v20 = *(float *)&v14;
    if ( *(float *)&v14 > (double)v21 )
      v21 = *(float *)&v14;
    if ( *(float *)&v18 < (double)v23 )
      v23 = *(float *)&v18;
    if ( *(float *)&v18 > (double)v19 )
      v19 = *(float *)&v18;
    i += (dword_65A9D0 - (__CFSHL__(dword_65A9D0 >> 31, 7) + (dword_65A9D0 >> 31 << 7))) >> 7;
    ++dword_81153C;
  }
  ++dword_81153C;
  v2 = (_DWORD *)((char *)&unk_810D34 + 8 * dword_81153C);
  *v2 = dword_810D3C[0];
  v2[1] = dword_810D40[0];
  flt_811544 = -(v21 + v20) * flt_599C73;
  flt_811548 = flt_599C73 * -(v19 + v23);
  for ( i = 0; i < dword_81153C; ++i )
  {
    *(float *)&dword_810D3C[2 * i] = flt_811544 + *(float *)&dword_810D3C[2 * i];
    *(float *)&dword_810D40[2 * i] = flt_811548 + *(float *)&dword_810D40[2 * i];
    v14 = dword_810D3C[2 * i];
    v18 = dword_810D40[2 * i];
    v22 = *(float *)&v14 * *(float *)&v14 + *(float *)&v18 * *(float *)&v18;
    if ( v22 > (double)v16 )
      v16 = v22;
  }
  sub_5471B0(v16);
  v3 = 0;
  flt_811540 = 1.0 / v16;
  for ( i = 0; ; ++i )
  {
    result = i;
    if ( i >= dword_81153C )
      break;
    v5 = flt_811540;
    *(float *)&dword_810D3C[2 * i] = flt_811540 * *(float *)&dword_810D3C[2 * i];
    *(float *)&dword_810D40[2 * i] = v5 * *(float *)&dword_810D40[2 * i];
  }
  for ( j = 0; j < 16; ++j )
  {
    v9 = (unsigned __int8)byte_7C4D8C[112 * j];
    v10 = (unsigned __int8)byte_7C4D8D[112 * j];
    v11 = (unsigned __int8)byte_7C4D8E[112 * j];
    v12 = (unsigned __int8)byte_7C4D8F[112 * j];
    sub_4EDF60(v3, v7);
    v8 *= 4;
    if ( v8 > 255 )
      v8 = 255;
    if ( v8 < 24 )
      v8 = 24;
    sub_4EE210(v6, &v9);
    dword_81A590[j] = (v10 << 8) | (v9 << 16) | 0xFF000000 | v11;
    result = j;
  }
  return result;
}
