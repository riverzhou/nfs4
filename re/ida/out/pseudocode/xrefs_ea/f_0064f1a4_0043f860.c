int __usercall sub_43F860@<eax>(_DWORD *a1@<eax>, float *a2@<edx>, int a3@<ebx>)
{
  int v3; // ecx
  int v4; // eax
  int v5; // edx
  float *v6; // esi
  int v7; // edx
  double v8; // st7
  float v10; // [esp+0h] [ebp-1Ch]
  float v11; // [esp+0h] [ebp-1Ch]
  float v12; // [esp+0h] [ebp-1Ch]
  float v13; // [esp+4h] [ebp-18h]
  float v14; // [esp+4h] [ebp-18h]
  float v15; // [esp+4h] [ebp-18h]
  float v16; // [esp+8h] [ebp-14h]
  float v17; // [esp+8h] [ebp-14h]
  float v18; // [esp+8h] [ebp-14h]
  int v20; // [esp+18h] [ebp-4h]

  v3 = dword_65A9D0;
  v4 = *a1 + 15;
  if ( v4 >= dword_65A9D0 )
    v4 -= dword_65A9D0;
  if ( -v4 % 30 < 0 )
  {
    if ( v4 + -v4 % 30 >= 0 )
      v5 = v4 + -v4 % 30;
    else
      v5 = dword_65A9D0 + v4 + -v4 % 30;
  }
  else if ( v4 + -v4 % 30 < dword_65A9D0 )
  {
    v5 = v4 + -v4 % 30;
  }
  else
  {
    v5 = v4 + -v4 % 30 - dword_65A9D0;
  }
  v20 = v5;
  v6 = (float *)(dword_64F1A4 + 84 * v5);
  v10 = *v6++;
  v13 = *v6;
  v16 = v6[1];
  v7 = dword_64F1A4 + 84 * v5;
  if ( a3 != 0 )
  {
    v11 = (double)*(int *)(v7 + 72)
        * *(float *)(dword_64F1A4 + 84 * v20 + 60)
        * *(float *)(dword_64F1A4 + 84 * v20 + 36)
        + v10;
    v14 = (double)*(int *)(dword_64F1A4 + 84 * v20 + 72)
        * *(float *)(dword_64F1A4 + 84 * v20 + 60)
        * *(float *)(dword_64F1A4 + 84 * v20 + 40)
        + v13;
    v8 = (double)*(int *)(dword_64F1A4 + 84 * v20 + 72)
       * *(float *)(dword_64F1A4 + 84 * v20 + 60)
       * *(float *)(dword_64F1A4 + 84 * v20 + 44)
       + v16;
  }
  else
  {
    v11 = v10
        - (double)*(int *)(v7 + 68)
        * *(float *)(dword_64F1A4 + 84 * v20 + 56)
        * *(float *)(dword_64F1A4 + 84 * v20 + 36);
    v14 = v13
        - (double)*(int *)(dword_64F1A4 + 84 * v20 + 68)
        * *(float *)(dword_64F1A4 + 84 * v20 + 56)
        * *(float *)(dword_64F1A4 + 84 * v20 + 40);
    v8 = v16
       - (double)*(int *)(dword_64F1A4 + 84 * v20 + 68)
       * *(float *)(dword_64F1A4 + 84 * v20 + 56)
       * *(float *)(dword_64F1A4 + 84 * v20 + 44);
  }
  v17 = v8;
  v12 = *(float *)(dword_64F1A4 + 84 * v20 + 12) * flt_592ACE + v11;
  v15 = *(float *)(dword_64F1A4 + 84 * v20 + 16) * flt_592ACE + v14;
  v18 = flt_592ACE * *(float *)(dword_64F1A4 + 84 * v20 + 20) + v17;
  *a2 = v12;
  a2[1] = v15;
  a2[2] = v18;
  dword_65A9D0 = v3;
  return v20;
}
