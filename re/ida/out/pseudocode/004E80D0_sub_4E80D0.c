int __userpurge sub_4E80D0@<eax>(
        int a1@<eax>,
        int a2@<edx>,
        int a3@<ecx>,
        int a4@<ebx>,
        int a5,
        int a6,
        int a7,
        int a8)
{
  int v8; // ecx
  int v9; // ebx
  int v10; // edx
  double v11; // st7
  int v12; // esi
  int v13; // edi
  int v14; // edx
  double v15; // st7
  int i; // [esp+4h] [ebp-24h]
  int j; // [esp+4h] [ebp-24h]
  int m; // [esp+4h] [ebp-24h]
  int k; // [esp+14h] [ebp-14h]
  int n; // [esp+14h] [ebp-14h]
  int v25; // [esp+18h] [ebp-10h]
  int v26; // [esp+1Ch] [ebp-Ch]
  int v27; // [esp+1Ch] [ebp-Ch]

  if ( a5 > 16 )
    sub_4010E0(aInitrenderTooM);
  dword_81EB34 = a1;
  dword_81EB38 = a2;
  dword_81EB3C = a4;
  dword_81EB40 = a3;
  dword_81EB44 = a6;
  dword_81EB48 = a5;
  dword_81EB4C = 0;
  dword_81EB50 = 0;
  dword_81EB54 = 0;
  dword_81EB58 = 0;
  for ( i = 0; i < dword_81EB48; ++i )
    dword_81EB60[2 * i] = sub_545990();
  if ( dword_81EB44 != 0 )
  {
    if ( a7 != 0 )
      v25 = 2;
    else
      v25 = 1;
    dword_821524 = sub_551970(dword_5C3998);
    sub_469100();
    dword_9E800C(2, 1);
    dword_9E800C(7, 1);
    dword_9E800C(13, 0);
    dword_81EBDC = (dword_81EB3C + 63 - (__CFSHL__((dword_81EB3C + 63) >> 31, 6) + ((dword_81EB3C + 63) >> 31 << 6))) >> 6;
    dword_81EBE0 = (dword_81EB40 + 63 - (__CFSHL__((dword_81EB40 + 63) >> 31, 6) + ((dword_81EB40 + 63) >> 31 << 6))) >> 6;
    for ( j = 0; j < dword_81EBE0; ++j )
    {
      for ( k = 0; k < dword_81EBDC; ++k )
      {
        dword_8213E4[10 * j + k] = sub_4690D0(64, 64, 4, 0, 0);
        flt_81EBE4[320 * j + 32 * k] = (float)(dword_81EB34 + k * (v25 << 6));
        flt_81EBE8[320 * j + 32 * k] = (float)(dword_81EB38 + j * (v25 << 6));
        dword_81EBEC[320 * j + 32 * k] = 1065352960;
        dword_81EBF0[320 * j + 32 * k] = 931135616;
        dword_81EBF4[320 * j + 32 * k] = -1;
        dword_81EBF8[320 * j + 32 * k] = 0;
        dword_81EBFC[320 * j + 32 * k] = 0;
        dword_81EC00[320 * j + 32 * k] = 0;
        flt_81EC04[320 * j + 32 * k] = (float)(dword_81EB34 + (k + 1) * (v25 << 6));
        flt_81EC08[320 * j + 32 * k] = (float)(dword_81EB38 + j * (v25 << 6));
        dword_81EC0C[320 * j + 32 * k] = 1065352960;
        dword_81EC10[320 * j + 32 * k] = 931135616;
        dword_81EC14[320 * j + 32 * k] = -1;
        dword_81EC18[320 * j + 32 * k] = 0;
        dword_81EC1C[320 * j + 32 * k] = 1065353216;
        dword_81EC20[320 * j + 32 * k] = 0;
        flt_81EC24[320 * j + 32 * k] = (float)(dword_81EB34 + (v25 << 6) * (k + 1));
        flt_81EC28[320 * j + 32 * k] = (float)(dword_81EB38 + (v25 << 6) * (j + 1));
        dword_81EC2C[320 * j + 32 * k] = 1065352960;
        dword_81EC30[320 * j + 32 * k] = 931135616;
        dword_81EC34[320 * j + 32 * k] = -1;
        dword_81EC38[320 * j + 32 * k] = 0;
        dword_81EC3C[320 * j + 32 * k] = 1065353216;
        dword_81EC40[320 * j + 32 * k] = 1065353216;
        flt_81EC44[320 * j + 32 * k] = (float)(dword_81EB34 + k * (v25 << 6));
        flt_81EC48[320 * j + 32 * k] = (float)(dword_81EB38 + (v25 << 6) * (j + 1));
        dword_81EC4C[320 * j + 32 * k] = 1065352960;
        dword_81EC50[320 * j + 32 * k] = 931135616;
        dword_81EC54[320 * j + 32 * k] = -1;
        dword_81EC58[320 * j + 32 * k] = 0;
        dword_81EC5C[320 * j + 32 * k] = 0;
        dword_81EC60[320 * j + 32 * k] = 1.0;
      }
    }
    v26 = a4 % 64;
    if ( a4 % 64 > 0 )
    {
      for ( m = 0; m < dword_81EBE0; ++m )
      {
        v8 = dword_81EB3C;
        v9 = dword_81EB34;
        v10 = dword_81EBDC << 7;
        *(float *)((char *)&flt_81EB84[320 * m] + v10) = (float)(dword_81EB34 + dword_81EB3C * v25 - 1);
        *(float *)((char *)&flt_81EBA4[320 * m] + v10) = (float)(v9 + v8 * v25 - 1);
        v11 = dbl_59A132;
        *(float *)((char *)&flt_81EB9C[320 * m] + v10) = ((double)v26 - 1.0 / (double)v25) * dbl_59A132;
        *(float *)((char *)&flt_81EBBC[320 * m] + v10) = v11 * ((double)v26 - 1.0 / (double)v25);
      }
    }
    v27 = a3 % 64;
    if ( a3 % 64 > 0 )
    {
      for ( n = 0; n < dword_81EBDC; ++n )
      {
        v12 = dword_81EB40;
        v13 = dword_81EB38;
        v14 = 320 * (dword_81EBE0 - 1);
        flt_81EC28[32 * n + v14] = (float)(dword_81EB38 + dword_81EB40 * v25 - 1);
        flt_81EC48[32 * n + v14] = (float)(v13 + v12 * v25 - 1);
        v15 = dbl_59A132;
        *(float *)&dword_81EC40[32 * n + v14] = ((double)v27 - 1.0 / (double)v25) * dbl_59A132;
        dword_81EC60[32 * n + v14] = v15 * ((double)v27 - 1.0 / (double)v25);
      }
    }
  }
  else
  {
    sub_544ED0(a7, a8);
  }
  return a6;
}
