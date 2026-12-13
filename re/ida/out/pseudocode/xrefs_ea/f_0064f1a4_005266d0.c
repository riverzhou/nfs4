double __usercall sub_5266D0@<st0>(int a1@<eax>, int a2@<edx>)
{
  int v2; // eax
  double v3; // st7
  int v4; // eax
  double v5; // st7
  float v8; // [esp+8h] [ebp-Ch]

  if ( 6 - *(_DWORD *)(dword_64F1A4 + 84 * a1 + 68) == a2 || *(_DWORD *)(dword_64F1A4 + 84 * a1 + 72) + 7 == a2 )
  {
    v2 = 84 * a1;
    if ( a2 >= 7 )
      v3 = (double)(a2 - 7) * *(float *)(dword_64F1A4 + v2 + 60) + flt_59EEA9;
    else
      v3 = (double)(1 - (7 - a2)) * *(float *)(dword_64F1A4 + v2 + 56) + flt_59EEA5;
    v8 = v3;
  }
  else
  {
    v4 = dword_64F1A4 + 84 * a1;
    if ( a2 >= 7 )
      v5 = (double)(a2 - 7) * *(float *)(v4 + 60) + *(float *)(dword_64F1A4 + 84 * a1 + 60) * flt_59EEAD;
    else
      v5 = (double)(1 - (7 - a2)) * *(float *)(v4 + 56) - *(float *)(dword_64F1A4 + 84 * a1 + 56) * flt_59EEAD;
    v8 = v5;
  }
  if ( *(float *)(dword_64F1A4 + 84 * a1 + 52) + flt_59EEA5 < v8 )
    v8 = *(float *)(dword_64F1A4 + 84 * a1 + 52) + flt_59EEA5;
  if ( flt_59EEA9 - *(float *)(dword_64F1A4 + 84 * a1 + 48) > v8 )
    return (float)(flt_59EEA9 - *(float *)(dword_64F1A4 + 84 * a1 + 48));
  return v8;
}
