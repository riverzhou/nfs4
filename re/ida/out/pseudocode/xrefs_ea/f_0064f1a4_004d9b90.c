void sub_4D9B90()
{
  int v0; // ebx
  int v1; // ecx
  int v2; // eax
  double v3; // st7
  int i; // [esp+4h] [ebp-Ch]
  int k; // [esp+4h] [ebp-Ch]
  int v6; // [esp+8h] [ebp-8h]
  int j; // [esp+Ch] [ebp-4h]

  v0 = dword_65A9D0;
  for ( i = 0; v0 > i; ++i )
  {
    v1 = dword_64F1A4;
    dword_80BB30[i] = *(float *)(dword_64F1A4 + 84 * i + 48);
    dword_80E0B0[i] = *(float *)(v1 + 84 * i + 52);
  }
  for ( j = 0; j < 4; ++j )
  {
    v6 = v0 - 1;
    for ( k = 0; v0 > k; ++k )
    {
      v2 = k + 1;
      if ( k + 1 >= v0 )
        v2 -= v0;
      dword_80BB30[k] = dword_80BB30[v6] + dword_80BB30[k];
      dword_80BB30[k] = dword_80BB30[v2] + dword_80BB30[k];
      v3 = flt_599B53;
      dword_80BB30[k] = dword_80BB30[k] * flt_599B53;
      dword_80E0B0[k] = dword_80E0B0[v6] + dword_80E0B0[k];
      dword_80E0B0[k] = dword_80E0B0[v2] + dword_80E0B0[k];
      dword_80E0B0[k] = v3 * dword_80E0B0[k];
      v6 = k;
    }
  }
  dword_65A9D0 = v0;
}
