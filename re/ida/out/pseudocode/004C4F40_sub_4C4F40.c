int sub_4C4F40()
{
  int v0; // ecx
  double v1; // st7
  double v2; // st7
  double v3; // st7
  double v4; // st7
  int v5; // ecx
  double v6; // st7
  int v7; // ecx
  double v8; // st7
  int v9; // ecx
  double v10; // st7
  int v11; // ecx
  __int64 v12; // rax
  int result; // eax
  char v14[8]; // [esp+0h] [ebp-34CAh] BYREF
  int v15; // [esp+8h] [ebp-34C2h]
  _BYTE v16[6308]; // [esp+A0Ch] [ebp-2ABEh]
  _BYTE v17[3868]; // [esp+22B0h] [ebp-121Ah]
  int v18; // [esp+31DCh] [ebp-2EEh]
  int v19; // [esp+31E0h] [ebp-2EAh]
  float v20; // [esp+3238h] [ebp-292h]
  _BYTE v21[224]; // [esp+323Ch] [ebp-28Eh]
  char v22[164]; // [esp+331Ch] [ebp-1AEh] BYREF
  int v23; // [esp+33C0h] [ebp-10Ah]
  char v24[4]; // [esp+33C8h] [ebp-102h] BYREF
  int v25; // [esp+33D4h] [ebp-F6h]
  int v26; // [esp+3450h] [ebp-7Ah]
  _DWORD v27[14]; // [esp+34A4h] [ebp-26h]
  int v28; // [esp+34DCh] [ebp+12h]
  int v29; // [esp+34E0h] [ebp+16h]
  int v30; // [esp+34E4h] [ebp+1Ah]
  int v31; // [esp+34E8h] [ebp+1Eh]
  int v32; // [esp+34ECh] [ebp+22h]
  int v33; // [esp+34F0h] [ebp+26h]
  int v34; // [esp+34F4h] [ebp+2Ah]
  int v35; // [esp+34F8h] [ebp+2Eh]
  int i; // [esp+34FCh] [ebp+32h]
  int v37; // [esp+3500h] [ebp+36h]
  int v38; // [esp+3504h] [ebp+3Ah]
  unsigned int v39; // [esp+3508h] [ebp+3Eh]
  int v40; // [esp+350Ch] [ebp+42h]
  int v41; // [esp+3510h] [ebp+46h]
  int v42; // [esp+3514h] [ebp+4Ah]
  int v43; // [esp+3518h] [ebp+4Eh]
  int v44; // [esp+351Ch] [ebp+52h]
  int v45; // [esp+3520h] [ebp+56h]
  int v46; // [esp+3524h] [ebp+5Ah]
  int v47; // [esp+3528h] [ebp+5Eh]
  int v48; // [esp+352Ch] [ebp+62h]
  int v49; // [esp+3530h] [ebp+66h]
  int v50; // [esp+3534h] [ebp+6Ah]
  int v51; // [esp+3538h] [ebp+6Eh]
  int v52; // [esp+353Ch] [ebp+72h]
  int v53; // [esp+3540h] [ebp+76h] BYREF
  int v54; // [esp+3544h] [ebp+7Ah]
  int v55; // [esp+3548h] [ebp+7Eh]

  v51 = 0;
  sub_547C8C();
  dword_7C4D1C = 0;
  dword_7C4D20 = 2;
  dword_7C4D14 = 1;
  dword_7C4D18 = 1;
  sub_547C8C();
  v50 = sub_451060(v14, &dword_7C4CE0);
  v50 = sub_451120(v0, 0);
  v37 = v27[v15];
  v50 = sub_451150();
  v49 = sub_4530B0();
  v39 = sub_453090();
  if ( v49 != 0 )
  {
    v40 = dword_7C4B4C;
    v41 = dword_7C4B48;
    v46 = dword_7C4C9C;
    qmemcpy(v17, &dword_7C3C10, sizeof(v17));
    v28 = dword_7C4B54;
    v29 = dword_7C4B58;
    v30 = dword_7C4B5C;
    v31 = dword_7C4B60;
    v32 = dword_7C4BA8;
    v33 = dword_7C4BAC;
    v34 = dword_7C4BB0;
    v35 = dword_7C4BB4;
    qmemcpy(&dword_7C3C04, v16, 6308);
    qmemcpy(&dword_7C3C10, v17, 3868);
    dword_7C4B54 = v28;
    dword_7C4B58 = v29;
    dword_7C4B5C = v30;
    dword_7C4B60 = v31;
    dword_7C4BA8 = v32;
    dword_7C4BAC = v33;
    dword_7C4BB0 = v34;
    dword_7C4BB4 = v35;
    dword_7C4D90 = v28;
    dword_7C4D94 = v29;
    dword_7C4D98 = v30;
    dword_7C4D9C = v31;
    dword_7C4D88[0] = v40;
    dword_7C4D84 = v41;
    dword_7C4B4C = v40;
    dword_7C4B48 = v41;
    dword_7C4C9C = v46;
    dword_7C4D24 = 0;
    dword_7C4D28 = 0;
    if ( v39 != 0 )
    {
      if ( v39 > 1 )
        goto LABEL_43;
      for ( i = 1; i < dword_7C4D44 && word_7C4C1A[i] != 0; ++i )
        ;
      if ( dword_7C4D44 - 1 > i )
      {
        qmemcpy((char *)&unk_7C4D64 + 112 * i, (char *)&unk_7C4D64 + 112 * i + 112, 112 * (dword_7C4D44 - i - 1));
        qmemcpy(&word_7C4BFA[i], &word_7C4BFA[i + 1], 2 * (dword_7C4D44 - i) - 2);
      }
      --dword_7C4D54;
      --dword_7C4D44;
      for ( i = 1; i < dword_7C4D44; ++i )
      {
        word_7C4C1A[i] = 1;
        dword_7C4DCC[28 * i] = i;
      }
    }
    sub_4C40E0();
  }
  else
  {
    dword_7C4CEC = v19;
    v50 = sub_4510F0(v24, &dword_7C4CDC);
    v1 = sub_472530() * dbl_598CF4;
    ((void (*)(void))_CHP)();
    v55 = (int)v1;
    fprintf_(&unk_5C4556, "Human Car's Rating:%d \n", (int)v1);
    v2 = sub_472530() * dbl_598CF4;
    ((void (*)(void))_CHP)();
    v55 = (int)v2;
    v50 = sub_476EF0();
    if ( v39 != 0 )
    {
      if ( v39 <= 1 )
      {
        for ( i = 0; i <= 16; ++i )
          word_7C4BFA[i] = i;
        memset_();
        dword_7C4D48 = 0;
        dword_7C4D4C = 0;
        dword_7C4D50 = 0;
        dword_7C4D58 = 0;
        dword_7C4D5C = 0;
        dword_7C4D60 = 0;
        dword_7C4D44 = 0;
        dword_7C4D54 = 0;
        v47 = 0;
        v48 = 0;
        dword_7C4D24 = 0;
        dword_7C4D28 = 0;
        sub_4C3440(0, 0);
        ++v47;
        ++v48;
        ++dword_7C4D4C;
        v42 = v18;
        for ( i = 0; i < v42; ++i )
        {
          if ( word_7C4C1A[v48] != 0 )
          {
            sub_4C3B10(v48, v48);
            ++v47;
            ++v48;
            ++dword_7C4D54;
          }
          else
          {
            sub_4C3B10(v48, v48);
            ++v48;
            ++v51;
          }
        }
        while ( *(int *)((char *)&dword_7C4BF4 + 2) >> 16 > v51 )
          --dword_7C4D54;
      }
      else
      {
        if ( v39 != 2 )
          goto LABEL_43;
        for ( i = 0; i <= 16; ++i )
          word_7C4BFA[i] = i;
        dword_7C4D48 = 0;
        dword_7C4D4C = 0;
        dword_7C4D50 = 0;
        dword_7C4D58 = 0;
        dword_7C4D5C = 0;
        dword_7C4D60 = 0;
        dword_7C4D44 = 0;
        dword_7C4D54 = 0;
        v47 = 0;
        v48 = 0;
        dword_7C4D24 = 0;
        dword_7C4D28 = 0;
        sub_4C3440(0, 0);
        ++v47;
        ++v48;
        ++dword_7C4D4C;
        v42 = v18;
        for ( i = 0; i < v42; ++i )
        {
          sub_4C3B10(v48, v48);
          ++v47;
          ++v48;
          ++dword_7C4D54;
        }
      }
    }
    else
    {
      for ( i = 0; i <= 16; ++i )
        word_7C4C3C[i] = i;
      sub_547C8C();
      dword_7C4D48 = 0;
      dword_7C4D4C = 0;
      dword_7C4D50 = 0;
      dword_7C4D58 = 0;
      dword_7C4D5C = 0;
      dword_7C4D60 = 0;
      dword_7C4D44 = 0;
      dword_7C4D54 = 0;
      v47 = 0;
      v48 = 0;
      dword_7C4D24 = 0;
      dword_7C4D28 = 0;
      sub_4C3440(0, 0);
      ++v47;
      ++v48;
      ++dword_7C4D4C;
      v42 = v18;
      for ( i = 0; i < v42; ++i )
      {
        sub_4C3B10(v48, v48);
        ++v47;
        ++v48;
        ++dword_7C4D54;
      }
    }
    dword_7C4D48 = dword_7C4D4C;
    dword_7C4D44 = dword_7C4D54 + dword_7C4D4C;
    sub_4C40E0();
  }
LABEL_43:
  v50 = sub_4510F0(v24, &dword_7C4CDC);
  dword_7C4D7C = v25;
  dword_7C4D20 = 2;
  dword_7C4D14 = 1;
  dword_7C4D1C = 0;
  if ( v20 >= 1.0 )
  {
    if ( v20 >= dbl_598CFC )
      dword_7C4D10 = 2;
    else
      dword_7C4D10 = 1;
  }
  else
  {
    dword_7C4D10 = 0;
  }
  if ( v39 == 2 )
  {
    v50 = sub_451090(v22, &dword_7C4CE0);
    if ( v50 != 0 )
    {
      v54 = dword_7C4D10;
      if ( v23 > 0 )
        ++v54;
      if ( v23 > 1 )
        ++v54;
      if ( v54 > 2 )
        v54 = 2;
      dword_7C4D10 = v54;
    }
  }
  v3 = v20;
  ((void (*)(void))_CHP)();
  v55 = (int)v3;
  v4 = (v20 - (double)(int)v3) * dbl_598D04 + dbl_598D0C;
  _CHP(1);
  dword_7C4D18 = (int)v4;
  for ( i = v5; i < dword_7C4D44; ++i )
  {
    v6 = sub_451B30() * flt_598D14;
    _CHP(v7);
    v38 = (int)v6;
    v8 = sub_451B70() * flt_598D14;
    _CHP(v9);
    v43 = (int)v8;
    v10 = sub_451BB0() * flt_598D14;
    _CHP(v11);
    v44 = (int)v10;
    do
    {
      do
      {
        rand_();
        v12 = rand_();
        v45 = v43 - 50 + (int)v12 % 51 + HIDWORD(v12);
      }
      while ( v45 < v38 );
    }
    while ( v45 > v44 );
    v50 = sub_4510F0(v24, 0);
    v50 = sub_450B50(&v53);
    if ( v52 != 0 )
    {
      v26 = 0;
      if ( v45 > 25 )
      {
        sub_547C8C();
        sub_547C8C();
      }
      if ( v45 > 50 )
        sub_547C8C();
      if ( v45 > 75 )
        sub_547C8C();
      v50 = sub_450CB0();
    }
  }
  sub_547C8C();
  dword_7C4CE4 = *(_DWORD *)&v21[28 * v49];
  dword_7C4CFC = *(_DWORD *)&v21[28 * v49 + 4];
  dword_7C4CF8 = *(_DWORD *)&v21[28 * v49 + 8];
  dword_7C4CF4 = *(_DWORD *)&v21[28 * v49 + 12];
  dword_7C4CF0 = *(_DWORD *)&v21[28 * v49 + 16];
  for ( i = 1; ; ++i )
  {
    result = i;
    if ( i >= dword_7C4D44 )
      break;
    dword_7C4D88[28 * i] = sub_4C61F0() & 1;
    if ( sub_472BE0() == 0 || dword_7C4CFC != 0 )
      dword_7C4D88[28 * i] = 0;
  }
  dword_7C4D34 = 0;
  dword_7C4D30 = 0;
  if ( dword_825D9C != 0 )
    dword_7C4CEC = 1;
  return result;
}
