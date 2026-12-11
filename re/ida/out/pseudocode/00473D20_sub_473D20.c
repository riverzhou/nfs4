int sub_473D20()
{
  int v0; // eax
  char *v1; // esi
  char *v2; // edi
  char v3; // al
  char v4; // al
  int i; // eax
  char *v6; // esi
  char *v7; // edi
  char v8; // al
  char v9; // al
  int v11; // edx
  char *v12; // esi
  char *v13; // edi
  char v14; // al
  char v15; // al
  int v16; // eax
  char *v17; // edi
  char *v18; // esi
  char v19; // al
  char v20; // al
  char *v21; // esi
  char *v22; // edi
  char v23; // al
  char v24; // al
  char *v25; // esi
  char *v26; // edi
  char v27; // al
  char v28; // al
  int v29; // [esp-4h] [ebp-2B4h]
  int v30; // [esp+0h] [ebp-2B0h] BYREF
  char v31[300]; // [esp+12Ch] [ebp-184h] BYREF
  char *v32; // [esp+258h] [ebp-58h]
  int v33; // [esp+25Ch] [ebp-54h]
  int v34; // [esp+260h] [ebp-50h]
  int v35; // [esp+264h] [ebp-4Ch]
  int v36; // [esp+268h] [ebp-48h]
  char *v37; // [esp+26Ch] [ebp-44h]
  int v38; // [esp+270h] [ebp-40h]
  int v39; // [esp+274h] [ebp-3Ch]
  _DWORD v40[2]; // [esp+278h] [ebp-38h] BYREF
  _WORD *v41; // [esp+280h] [ebp-30h]
  int v42; // [esp+288h] [ebp-28h]
  int v43; // [esp+28Ch] [ebp-24h]
  int k; // [esp+290h] [ebp-20h]
  int v45; // [esp+294h] [ebp-1Ch]
  int j; // [esp+298h] [ebp-18h]
  int v47; // [esp+29Ch] [ebp-14h]
  int *v48; // [esp+2A0h] [ebp-10h]
  int v49; // [esp+2A8h] [ebp-8h]
  int v50; // [esp+2ACh] [ebp-4h]

  sub_473490();
  v36 = sub_472070();
  v0 = sub_473A00();
  while ( 1 )
  {
    v37 = (char *)v0;
    if ( v0 == 0 )
      break;
    v33 = 0;
    v1 = v37;
    v2 = v31;
    do
    {
      v3 = *v1;
      *v2 = *v1;
      if ( v3 == 0 )
        break;
      v4 = v1[1];
      v1 += 2;
      v2[1] = v4;
      v2 += 2;
    }
    while ( v4 != 0 );
    v43 = strrchr_(v30);
    if ( v43 != 0 )
      ++v43;
    else
      v43 = (int)v37;
    v37 = (char *)v43;
    for ( i = sub_471EE0(); ; i = sub_471F20() )
    {
      v42 = i;
      if ( i == 0 )
        break;
      if ( stricmp_() == 0 )
      {
        v33 = 1;
        break;
      }
    }
    if ( v33 != 0 )
      goto LABEL_79;
    ++v36;
    sub_4A0540();
    v29 = sub_4C7080();
    sprintf_(&v31[strlen(v31)], aFedataS, v29);
    v39 = fopen_();
    if ( v39 != 0 )
    {
      v34 = 0;
      fseek_();
      v40[0] = ftell_();
      v40[1] = 0;
    }
    else
    {
      v6 = v31;
      v7 = (char *)&v30;
      do
      {
        v8 = *v6;
        *v7 = *v6;
        if ( v8 == 0 )
          break;
        v9 = v6[1];
        v6 += 2;
        v7[1] = v9;
        v7 += 2;
      }
      while ( v9 != 0 );
      v43 = strrchr_(v30) + 1;
      sprintf_(v43, aCarViv);
      v34 = sub_510620();
      if ( v34 == 0 )
      {
        --v36;
        goto LABEL_79;
      }
      v43 = strrchr_(v30) + 1;
      sub_510890(v40, v43);
    }
    if ( v40[0] == 0 )
    {
      if ( v34 != 0 )
        sub_510850();
      else
        fclose_();
      goto LABEL_48;
    }
    v32 = (char *)sub_545990();
    v41 = (_WORD *)sub_545990();
    if ( v32 == nullptr || v41 == nullptr )
    {
      if ( v34 != 0 )
        sub_510850();
      else
        fclose_();
      if ( v32 != nullptr )
        sub_545B30();
      if ( v41 != nullptr )
        sub_545B30();
      return -1;
    }
    memset_();
    fseek_();
    fread_(v39, v40[0]);
    if ( v34 != 0 )
      sub_510850();
    else
      fclose_();
    qmemcpy(v32, v41 + 1, 0x3BCu);
    v11 = *v41 & 0xF;
    v32[892] &= 0xF0u;
    *((_DWORD *)v32 + 223) |= v11;
    if ( v32[902] != 10 )
    {
      sub_545B30();
      if ( v41 != nullptr )
        sub_545B30();
      goto LABEL_48;
    }
    if ( dword_825D6C == 0 || *((_DWORD *)v32 + 199) == 16 )
    {
      v38 = sub_473710();
      if ( v38 == 0 )
      {
        sub_545B30();
        sub_545B30();
        return -1;
      }
      v12 = v32 + 272;
      v13 = v32 + 789;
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
      v16 = sub_4735D0();
      v17 = v32 + 16;
      v18 = (char *)v16;
      do
      {
        v19 = *v18;
        *v17 = *v18;
        if ( v19 == 0 )
          break;
        v20 = v18[1];
        v18 += 2;
        v17[1] = v20;
        v17 += 2;
      }
      while ( v20 != 0 );
      v21 = v37;
      v22 = v32 + 272;
      do
      {
        v23 = *v21;
        *v22 = *v21;
        if ( v23 == 0 )
          break;
        v24 = v21[1];
        v21 += 2;
        v22[1] = v24;
        v22 += 2;
      }
      while ( v24 != 0 );
      v25 = v37;
      v26 = v32 + 528;
      do
      {
        v27 = *v25;
        *v26 = *v25;
        if ( v27 == 0 )
          break;
        v28 = v25[1];
        v25 += 2;
        v26[1] = v28;
        v26 += 2;
      }
      while ( v28 != 0 );
      strncpy_();
      *(_DWORD *)v32 = 0;
      sub_472000();
      sub_4735D0();
      *((_DWORD *)v32 + 200) = sub_4739E0();
      if ( sub_473CD0() != 0 )
        v32[889] |= 4u;
      if ( sub_473B80() != 0 )
        v32[889] |= 0x10u;
      if ( sub_473C20() != 0 )
        v32[889] |= 8u;
      if ( sub_473C80() != 0 )
        v32[889] |= 0x20u;
      dword_68A228 = (int)v32;
      sub_475430();
      v35 = sub_4756E0();
      if ( (v32[889] & 0x40) == 0 )
      {
        v45 = 1;
        for ( j = 0; ; j = 0 )
        {
          while ( j < 4 )
          {
            if ( (unsigned __int8)v32[4 * j + 903 + v45] < (unsigned __int8)v32[4 * j + 902 + v45] )
              v32[4 * j + 903 + v45] = v32[4 * j + 902 + v45];
            ++j;
          }
          if ( ++v45 >= 4 )
            break;
        }
      }
LABEL_79:
      v0 = sub_473AC0();
    }
    else
    {
      sub_545B30();
      if ( v41 != nullptr )
        sub_545B30();
LABEL_48:
      --v36;
      v0 = sub_473AC0();
    }
  }
  sub_472070();
  sub_472400();
  word_68A022 = 760;
  word_68A024 = 756;
  word_68A026 = 757;
  word_68A028 = 758;
  word_68A02A = 759;
  dword_5B30FC = -15041429;
  dword_5B3100 = -15041429;
  dword_5B3104 = -15041429;
  dword_5B3108 = -15041429;
  dword_5B310C = -15041429;
  for ( k = 0; sub_472060() > k; ++k )
  {
    v32 = (char *)sub_4734F0();
    if ( sub_472EA0() != 0 )
      break;
    word_68A02C[k] = k + 2415;
    word_5B309A[k] = 1;
    dword_5B3110[k] = -15041429;
    if ( sub_4737A0() != 0 )
    {
      word_5B309A[k] = 0;
      dword_5B3110[k] = -7307136;
    }
  }
  word_68A02C[k] = 0;
  for ( k = 0; sub_472060() > k; ++k )
  {
    v32 = (char *)sub_4734F0();
    v48 = (int *)sub_472920();
    v47 = *v48;
    if ( v47 == 33 )
    {
      dword_689FBC = k;
      break;
    }
    word_689FC0[k] = k + 2415;
    word_5B2EA4[k] = 1;
    dword_5B2F08[k] = -15041429;
    dword_5B2FCC[k] = -15041429;
    if ( sub_4737A0() != 0 )
    {
      word_5B2EA4[k] = 0;
      dword_5B2F08[k] = -7307136;
    }
  }
  word_689FC0[k] = 0;
  memset_();
  v50 = sub_471EE0();
  v49 = 0;
  while ( v50 != 0 )
  {
    dword_68A15C[*(_DWORD *)(v50 + 796)] = v49++;
    v50 = sub_471F20();
  }
  sub_474640();
  sub_473920();
  sub_53DA50();
  sub_53DA50();
  sub_4509D0();
  return 0;
}
