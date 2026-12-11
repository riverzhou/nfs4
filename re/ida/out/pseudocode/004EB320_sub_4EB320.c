int __usercall sub_4EB320@<eax>(_DWORD *a1@<eax>, const void *a2@<edx>, unsigned int a3@<ebx>)
{
  char *v4; // edi
  char *v5; // esi
  char v6; // al
  char v7; // al
  char *v8; // esi
  char *v9; // edi
  char v10; // al
  char v11; // al
  char *v12; // esi
  char *v13; // edi
  char v14; // al
  char v15; // al
  char *v16; // esi
  char *v17; // edi
  char v18; // al
  char v19; // al
  char *v20; // edi
  char *v21; // esi
  char v22; // al
  char v23; // al
  char v24[300]; // [esp+0h] [ebp-268h] BYREF
  _BYTE v25[300]; // [esp+12Ch] [ebp-13Ch] BYREF
  unsigned int v26; // [esp+258h] [ebp-10h]
  const void *v27; // [esp+25Ch] [ebp-Ch]
  int v28; // [esp+260h] [ebp-8h]
  _DWORD *v29; // [esp+264h] [ebp-4h]

  v29 = a1;
  v27 = a2;
  v26 = a3;
  if ( *a1 == 0 )
  {
    if ( v29[4] != 0 )
    {
      if ( fwrite_(v29[4], v26) == 0 )
      {
        fclose_();
        v29[4] = 0;
        *v29 = 1;
        return -1;
      }
    }
    else
    {
      qmemcpy((void *)(v29[2] + v29[3]), v27, v26);
    }
    v29[3] += v26;
    if ( v29[3] != v29[1] )
      return 0;
    if ( v29[4] != 0 )
    {
      fclose_();
      v29[4] = 0;
      sub_4EB210(dword_5BCFB0, (int)&unk_8219E8, 300);
    }
    else
    {
      *v29 = 1;
      v4 = v24;
      v5 = (char *)sub_4FC9D0();
      do
      {
        v6 = *v5;
        *v4 = *v5;
        if ( v6 == 0 )
          break;
        v7 = v5[1];
        v5 += 2;
        v4[1] = v7;
        v4 += 2;
      }
      while ( v7 != 0 );
      v8 = aCars_3;
      sub_4A0540();
      v9 = &v24[strlen(v24)];
      do
      {
        v10 = *v8;
        *v9 = *v8;
        if ( v10 == 0 )
          break;
        v11 = v8[1];
        v8 += 2;
        v9[1] = v11;
        v9 += 2;
      }
      while ( v11 != 0 );
      sub_4A0540();
      v28 = strrchr_() + 1;
      sub_471A10();
      v12 = aCarpTxt_0;
      sub_54CE60();
      sub_4A0540();
      v13 = &v24[strlen(v24)];
      do
      {
        v14 = *v12;
        *v13 = *v12;
        if ( v14 == 0 )
          break;
        v15 = v12[1];
        v12 += 2;
        v13[1] = v15;
        v13 += 2;
      }
      while ( v15 != 0 );
      v16 = v24;
      v17 = v25;
      sub_4A05B0();
      sub_54D430();
      do
      {
        v18 = *v16;
        *v17 = *v16;
        if ( v18 == 0 )
          break;
        v19 = v16[1];
        v16 += 2;
        v17[1] = v19;
        v17 += 2;
      }
      while ( v19 != 0 );
      v28 = strrchr_() + 1;
      v20 = (char *)v28;
      v21 = aCarViv_1;
      do
      {
        v22 = *v21;
        *v20 = *v21;
        if ( v22 == 0 )
          break;
        v23 = v21[1];
        v21 += 2;
        v20[1] = v23;
        v20 += 2;
      }
      while ( v23 != 0 );
      sub_475800();
      sub_4A05B0();
      sub_475900(v25);
      sub_473D20();
      sub_475A80();
      sub_475AB0();
      sub_475B50();
      sub_475B20();
      sub_475AF0();
      sub_475B80();
      sub_473D20();
    }
  }
  return 0;
}
