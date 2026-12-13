int __usercall sub_41DA90@<eax>(int a1@<eax>)
{
  int v2; // eax
  int v3; // eax
  int v4; // edx
  int v5; // eax
  int v7; // [esp+8h] [ebp-1Ch]
  int v8; // [esp+Ch] [ebp-18h]
  float v9; // [esp+10h] [ebp-14h]
  int v10; // [esp+14h] [ebp-10h]
  int v11; // [esp+18h] [ebp-Ch]
  int i; // [esp+1Ch] [ebp-8h]

  v10 = *(_DWORD *)(a1 + 248);
  if ( *(int *)(a1 + 2084) >= 1099893939 )
  {
    if ( sub_41D9E0(a1) )
      return 1;
    v11 = sub_41CA10(a1, 3.0, 6, 21);
    v9 = sub_5470C0(dword_64F1A4 + 84 * v11 + 24, dword_64F1A4 + 84 * v11 + 24);
    if ( v9 < dbl_591FC8 )
      return 1;
    if ( (int)(*(float *)(a1 + 2084) * flt_591FD0 * dbl_591FD8) >= 1 )
    {
      if ( (int)(*(float *)(a1 + 2084) * flt_591FD0 * dbl_591FD8) <= 50 )
        v2 = (int)(*(float *)(a1 + 2084) * flt_591FD0 * dbl_591FD8);
      else
        v2 = 50;
    }
    else
    {
      v2 = 1;
    }
    v7 = v2;
    if ( *(float *)(a1 + 2080) <= 0.0 )
      v3 = -1;
    else
      v3 = 1;
    v8 = v3;
    for ( i = 0; i < v7; ++i )
    {
      v4 = i * v8 + v10;
      v5 = v4;
      if ( i * v8 < 0 )
      {
        if ( v4 < 0 )
          v5 = dword_65A9D0 + v4;
      }
      else if ( v4 >= dword_65A9D0 )
      {
        v5 = v4 - dword_65A9D0;
      }
      if ( *(float *)(a1 + 144) * flt_591FE0 > (double)*(int *)(dword_64F1A4 + 84 * v5 + 68)
                                             * *(float *)(dword_64F1A4 + 84 * v5 + 56)
                                             + (double)*(int *)(dword_64F1A4 + 84 * v5 + 72)
                                             * *(float *)(dword_64F1A4 + 84 * v5 + 60) )
        return 1;
      if ( *(_DWORD *)(dword_64F1A4 + 84 * v10 + 72) + *(_DWORD *)(dword_64F1A4 + 84 * v10 + 68) > *(_DWORD *)(84 * v5 + dword_64F1A4 + 68)
                                                                                                 + *(_DWORD *)(84 * v5 + dword_64F1A4 + 72) )
        return 1;
      if ( sub_41DE40() != 0 )
        return 1;
    }
  }
  return 0;
}
