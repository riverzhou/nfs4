int __usercall sub_4F3C90@<eax>(int a1@<eax>)
{
  int v1; // edx
  int v2; // eax
  float v4; // [esp+Ch] [ebp-Ch]
  float v6; // [esp+14h] [ebp-4h]

  v1 = a1 + 1;
  if ( a1 + 1 >= dword_65A9D0 )
    v1 -= dword_65A9D0;
  v4 = *(float *)(dword_64F1A4 + 84 * v1) - *(float *)(dword_64F1A4 + 84 * a1);
  v2 = a1 + 1;
  if ( a1 + 1 >= dword_65A9D0 )
    v2 -= dword_65A9D0;
  v6 = *(float *)(dword_64F1A4 + 84 * v2 + 8) - *(float *)(dword_64F1A4 + 84 * a1 + 8);
  sub_547250(v4, v6);
  return (int)(v4 * dbl_59A485);
}
