double __userpurge sub_41E0D0@<st0>(int a1@<eax>, int a2@<edx>, float a3)
{
  int v3; // eax
  double v4; // st7
  int v5; // eax
  double v6; // st7
  float v9; // [esp+8h] [ebp-Ch]
  float v10; // [esp+8h] [ebp-Ch]
  float v11; // [esp+8h] [ebp-Ch]
  float v12; // [esp+8h] [ebp-Ch]
  float v13; // [esp+8h] [ebp-Ch]

  if ( 6 - *(_DWORD *)(dword_64F1A4 + 84 * a2 + 68) == a1 || *(_DWORD *)(dword_64F1A4 + 84 * a2 + 72) + 7 == a1 )
  {
    v3 = 84 * a2;
    if ( a1 >= 7 )
    {
      v10 = (double)(a1 - 7) * *(float *)(dword_64F1A4 + v3 + 60);
      v4 = v10 + a3;
    }
    else
    {
      v9 = (double)(1 - (7 - a1)) * *(float *)(dword_64F1A4 + v3 + 56);
      v4 = v9 - a3;
    }
    v11 = v4;
  }
  else
  {
    v5 = dword_64F1A4 + 84 * a2;
    if ( a1 >= 7 )
    {
      v13 = (double)(a1 - 7) * *(float *)(v5 + 60);
      v6 = *(float *)(dword_64F1A4 + 84 * a2 + 60) * flt_591FE4 + v13;
    }
    else
    {
      v12 = (double)(1 - (7 - a1)) * *(float *)(v5 + 56);
      v6 = v12 - *(float *)(dword_64F1A4 + 84 * a2 + 56) * flt_591FE4;
    }
    v11 = v6;
  }
  if ( *(float *)(dword_64F1A4 + 84 * a2 + 52) - a3 < v11 )
    v11 = *(float *)(dword_64F1A4 + 84 * a2 + 52) - a3;
  if ( a3 - *(float *)(dword_64F1A4 + 84 * a2 + 48) > v11 )
    return (float)(a3 - *(float *)(dword_64F1A4 + 84 * a2 + 48));
  return v11;
}
