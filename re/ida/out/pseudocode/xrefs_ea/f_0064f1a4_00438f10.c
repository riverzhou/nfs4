int __usercall sub_438F10@<eax>(float *a1@<eax>)
{
  double v1; // st7
  double v2; // st6
  int i; // [esp+0h] [ebp-18h]
  int v5; // [esp+4h] [ebp-14h]
  float v6; // [esp+8h] [ebp-10h]
  float v7; // [esp+14h] [ebp-4h]

  v5 = 0;
  v1 = a1[2] - *(float *)(dword_64F1A4 + 8);
  v2 = *a1 - *(float *)dword_64F1A4;
  v6 = v1 * v1 + v2 * v2;
  for ( i = 4; i < dword_65A9D0; i += 4 )
  {
    v7 = (a1[2] - *(float *)(dword_64F1A4 + 84 * i + 8)) * (a1[2] - *(float *)(dword_64F1A4 + 84 * i + 8))
       + (*a1 - *(float *)(dword_64F1A4 + 84 * i)) * (*a1 - *(float *)(84 * i + dword_64F1A4));
    if ( v7 < (double)v6 )
    {
      v5 = i;
      v6 = (a1[2] - *(float *)(dword_64F1A4 + 84 * i + 8)) * (a1[2] - *(float *)(dword_64F1A4 + 84 * i + 8))
         + (*a1 - *(float *)(dword_64F1A4 + 84 * i)) * (*a1 - *(float *)(84 * i + dword_64F1A4));
    }
  }
  return v5;
}
