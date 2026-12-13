int __usercall sub_439D60@<eax>(float *a1@<eax>, int a2@<edx>)
{
  double v2; // st5
  int i; // [esp+8h] [ebp-1Ch]
  int v5; // [esp+Ch] [ebp-18h]
  int v6; // [esp+18h] [ebp-Ch]
  float v7; // [esp+1Ch] [ebp-8h]
  float v8; // [esp+20h] [ebp-4h]

  v5 = 8 * a2;
  v6 = 8 * a2;
  v8 = (a1[2] - *(float *)(dword_64F1A4 + 672 * a2 + 8)) * (a1[2] - *(float *)(dword_64F1A4 + 672 * a2 + 8))
     + (*a1 - *(float *)(dword_64F1A4 + 672 * a2)) * (*a1 - *(float *)(dword_64F1A4 + 672 * a2));
  for ( i = 1; i < dword_5E0B58[378 * a2]; ++i )
  {
    ++v5;
    v2 = *a1 - *(float *)(dword_64F1A4 + 84 * v5);
    v7 = (a1[2] - *(float *)(dword_64F1A4 + 84 * v5 + 8)) * (a1[2] - *(float *)(dword_64F1A4 + 84 * v5 + 8)) + v2 * v2;
    if ( v7 < (double)v8 )
    {
      v6 = v5;
      v8 = (a1[2] - *(float *)(dword_64F1A4 + 84 * v5 + 8)) * (a1[2] - *(float *)(dword_64F1A4 + 84 * v5 + 8)) + v2 * v2;
    }
  }
  return v6;
}
