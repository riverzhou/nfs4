float *__usercall sub_40B340@<eax>(int a1@<eax>, int *a2@<edx>, float *a3@<ebx>)
{
  int v3; // eax
  int v4; // ecx
  int v5; // ebx
  double v6; // st7
  int v7; // ebx
  int v8; // ecx
  int v10; // [esp+0h] [ebp-20h]
  int v11; // [esp+4h] [ebp-1Ch]
  int v12; // [esp+8h] [ebp-18h]
  int i; // [esp+Ch] [ebp-14h]
  int v17; // [esp+1Ch] [ebp-4h]

  v10 = unk_5CCA30;
  v11 = unk_5CCA34;
  v12 = unk_5CCA38;
  *a3 = 0.0;
  for ( i = 0; i < dword_661A84; ++i )
  {
    if ( a1 == dword_661CC8[i] )
    {
      sub_444820(v10, v11, v12);
      v7 = 2 * (i / 2) + 2;
      if ( dword_7C4CF0 != 0 )
      {
        v8 = 2 * (i / 2) + 2 + v17;
        v3 = v8;
        if ( v7 < 0 )
        {
          if ( v8 < 0 )
            v3 = dword_65A9D0 + v8;
        }
        else if ( v8 >= dword_65A9D0 )
        {
          v3 = v8 - dword_65A9D0;
        }
      }
      else
      {
        v4 = -v7;
        v5 = v17 - (2 * (i / 2) + 2);
        v3 = v5;
        if ( v4 < 0 )
        {
          if ( v5 < 0 )
            v3 = v17 - (2 * (i / 2) + 2) + dword_65A9D0;
        }
        else if ( v5 >= dword_65A9D0 )
        {
          v3 = v5 - dword_65A9D0;
        }
      }
      *a2 = v3;
      if ( (i % 2 == 0) != dword_5ACEB0 > 0 )
        v6 = -((double)*(int *)(dword_64F1A4 + 84 * *a2 + 68) * *(float *)(dword_64F1A4 + 84 * *a2 + 56));
      else
        v6 = (double)*(int *)(dword_64F1A4 + 84 * *a2 + 72) * *(float *)(dword_64F1A4 + 84 * *a2 + 60);
      *a3 = v6 * dbl_5914A0;
    }
  }
  a3[2] = 0.0;
  a3[1] = 0.5;
  return a3;
}
