int __usercall sub_408730@<eax>(int a1@<eax>)
{
  int v1; // eax
  int v2; // eax
  int v3; // eax
  int v4; // eax
  int v5; // eax
  int v6; // eax
  int v7; // eax
  int v8; // eax
  float *v9; // esi
  int result; // eax
  float v12; // [esp+0h] [ebp-40h]
  float v13; // [esp+4h] [ebp-3Ch]
  float v14; // [esp+8h] [ebp-38h]
  float v15; // [esp+Ch] [ebp-34h]
  float v16; // [esp+10h] [ebp-30h]
  float v17; // [esp+14h] [ebp-2Ch]
  float v18; // [esp+18h] [ebp-28h]
  float v19; // [esp+18h] [ebp-28h]
  float v20; // [esp+1Ch] [ebp-24h]
  float v21; // [esp+20h] [ebp-20h]
  float v22; // [esp+24h] [ebp-1Ch]
  float v23; // [esp+24h] [ebp-1Ch]
  int i; // [esp+30h] [ebp-10h]
  int j; // [esp+30h] [ebp-10h]

  for ( i = 0; i < 3; ++i )
  {
    if ( dword_7C4CF0 != 0 )
      v1 = 1;
    else
      v1 = -1;
    if ( (2 * i + 3) * v1 < 0 )
    {
      if ( dword_7C4CF0 != 0 )
        v6 = 1;
      else
        v6 = -1;
      if ( v6 * (2 * i + 3) + *(_DWORD *)(a1 + 4) >= 0 )
      {
        if ( dword_7C4CF0 != 0 )
          v8 = 1;
        else
          v8 = -1;
        v4 = v8 * (2 * i + 3) + *(_DWORD *)(a1 + 4);
      }
      else
      {
        if ( dword_7C4CF0 != 0 )
          v7 = 1;
        else
          v7 = -1;
        v4 = dword_65A9D0 + v7 * (2 * i + 3) + *(_DWORD *)(a1 + 4);
      }
    }
    else
    {
      if ( dword_7C4CF0 != 0 )
        v2 = 1;
      else
        v2 = -1;
      if ( v2 * (2 * i + 3) + *(_DWORD *)(a1 + 4) < dword_65A9D0 )
      {
        if ( dword_7C4CF0 != 0 )
          v5 = 1;
        else
          v5 = -1;
        v4 = v5 * (2 * i + 3) + *(_DWORD *)(a1 + 4);
      }
      else
      {
        if ( dword_7C4CF0 != 0 )
          v3 = 1;
        else
          v3 = -1;
        v4 = v3 * (2 * i + 3) + *(_DWORD *)(a1 + 4) - dword_65A9D0;
      }
    }
    v22 = (double)i * dbl_59122F * dbl_591237 + dbl_59123F;
    v23 = (double)*(int *)(dword_64F1A4 + 84 * v4 + 72) * *(float *)(dword_64F1A4 + 84 * v4 + 60) * v22;
    v9 = (float *)(dword_64F1A4 + 84 * v4);
    v18 = *v9++;
    v17 = *(float *)(dword_64F1A4 + 84 * v4 + 44) * v23;
    v16 = *(float *)(dword_64F1A4 + 84 * v4 + 40) * v23;
    v15 = *(float *)(dword_64F1A4 + 84 * v4 + 36) * v23;
    __asm { ffree   st }
    v21 = v9[1] + v17;
    v20 = *v9 + v16;
    v19 = v18 + v15;
    v12 = v19;
    v13 = v20;
    v14 = v21;
    sub_4302A0(LODWORD(v19), LODWORD(v20), LODWORD(v21), v4);
  }
  *(_DWORD *)(a1 + 512) = 0;
  result = 0;
  for ( j = 0; j < 3; ++j )
  {
    *(_DWORD *)(a1 + 4 * j + 516) = sub_5225D0(LODWORD(v12), LODWORD(v13), LODWORD(v14));
    if ( *(_DWORD *)(a1 + 4 * j + 516) != 0 )
    {
      sub_522620();
      ++*(_DWORD *)(a1 + 512);
    }
    result = j;
  }
  return result;
}
