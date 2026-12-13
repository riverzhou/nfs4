int sub_444700()
{
  int v0; // ecx
  int v1; // eax
  int v2; // eax
  double v3; // st7
  int result; // eax
  int i; // [esp+8h] [ebp-Ch]
  int v6; // [esp+Ch] [ebp-8h]
  int v7; // [esp+10h] [ebp-4h]
  int v8; // [esp+10h] [ebp-4h]

  v0 = dword_65A9D0;
  v6 = dword_7C4D54 + dword_7C4D4C - 1;
  for ( i = 0; ; ++i )
  {
    result = i;
    if ( i > v6 )
      break;
    if ( dword_7C4D54 + dword_7C4D4C == 2 )
      v7 = -1;
    else
      v7 = 3 * (i - v6) - 1;
    if ( dword_7C4CF0 != 0 )
    {
      v8 = -v7;
    }
    else
    {
      if ( v7 < 0 )
      {
        v1 = v0 + v7;
      }
      else if ( v0 > v7 )
      {
        v1 = v7;
      }
      else
      {
        v1 = v7 - v0;
      }
      v8 = v1;
    }
    dword_671118[2 * i] = v8;
    v2 = 84 * v8;
    if ( (i & 1) != 0 )
      v3 = dbl_592FBC + *(float *)(dword_64F1A4 + v2 + 60) * dbl_592FBC;
    else
      v3 = dbl_592FC4 - *(float *)(dword_64F1A4 + v2 + 56) * dbl_592FBC;
    flt_67111C[2 * i] = v3;
  }
  dword_65A9D0 = v0;
  return result;
}
