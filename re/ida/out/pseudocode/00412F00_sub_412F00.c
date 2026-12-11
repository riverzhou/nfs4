void sub_412F00()
{
  char *v0; // esi
  char *v1; // edi
  char v2; // al
  char v3; // al
  char *v4; // edi
  char *v5; // esi
  char v6; // al
  char v7; // al
  char *v8; // edi
  char *v9; // esi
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
  char *v20; // esi
  char *v21; // edi
  char v22; // al
  char v23; // al
  int v24; // eax
  int v25; // eax
  int v26; // ecx
  int v27; // eax
  int v28; // eax
  int v29; // ecx
  char v30[260]; // [esp+0h] [ebp-3C8h] BYREF
  char v31; // [esp+104h] [ebp-2C4h] BYREF
  char v32[388]; // [esp+208h] [ebp-1C0h] BYREF
  _DWORD v33[7]; // [esp+38Ch] [ebp-3Ch]
  _BYTE v34[16]; // [esp+3A8h] [ebp-20h] BYREF
  int v35; // [esp+3B8h] [ebp-10h]
  int i; // [esp+3BCh] [ebp-Ch]
  int v37; // [esp+3C0h] [ebp-8h]
  _DWORD *v38; // [esp+3C4h] [ebp-4h]

  qmemcpy(v33, &off_5ACE74, sizeof(v33));
  if ( dword_7C4BF4 == 3 )
  {
    if ( (dword_7C3C10 == 0 || dword_7C3C10 == 5 || dword_7C3C10 == dword_7C4BF4 || dword_7C3C10 == 4)
      && (dword_7C4CE4 == 0 || dword_7C4CE4 == 5) )
    {
      v0 = aB_0;
    }
    else
    {
      v0 = (char *)v33[dword_7C3C10];
    }
    v1 = v34;
    do
    {
      v2 = *v0;
      *v1 = *v0;
      if ( v2 == 0 )
        break;
      v3 = v0[1];
      v0 += 2;
      v1[1] = v3;
      v1 += 2;
    }
    while ( v3 != 0 );
    dword_5CCDF8 = 0;
    v37 = 15;
    for ( i = 0; i < dword_661A60; ++i )
    {
      *(_DWORD *)&v32[4 * i + 324] = *(_DWORD *)(dword_661D58[i] + 488);
      *(_DWORD *)&v32[4 * i + 260] = *(_DWORD *)(*(_DWORD *)(dword_661D58[i] + 536) + 20);
      v4 = &v31;
      v5 = (char *)sub_472590();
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
      v35 = sub_45E400((unsigned __int8)byte_7C4D8D[112 * i], (unsigned __int8)byte_7C4D8D[112 * i]);
      if ( *(_DWORD *)&v32[4 * i + 260] < 0x32u && sub_472EA0() == 0 )
      {
        v38 = (_DWORD *)sub_472920();
        v8 = v30;
        v9 = (char *)sub_4FC9D0(*(_DWORD *)v30);
        do
        {
          v10 = *v9;
          *v8 = *v9;
          if ( v10 == 0 )
            break;
          v11 = v9[1];
          v9 += 2;
          v8[1] = v11;
          v8 += 2;
        }
        while ( v11 != 0 );
        sub_4A0540();
        v12 = (char *)sub_472720();
        v13 = &v30[strlen(v30)];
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
        sub_4A0540();
        if ( dword_7C4CE4 < 10 )
          v16 = aIpspchn;
        else
          v16 = aIpspch;
        v17 = v32;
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
        v20 = v34;
        v21 = &v32[strlen(v32)];
        do
        {
          v22 = *v20;
          *v21 = *v20;
          if ( v22 == 0 )
            break;
          v23 = v20[1];
          v20 += 2;
          v21[1] = v23;
          v21 += 2;
        }
        while ( v23 != 0 );
        if ( *(_DWORD *)&v32[4 * i + 324] <= 1u && dword_7C4BEC == 1 )
        {
          v24 = sub_4730C0();
          v25 = sub_473180(v24, *(_DWORD *)&v32[4 * i + 324]);
          if ( v26 == v25 || *v38 == 42 || *v38 == 24 )
          {
            v35 = 99;
            sub_44F140(11, 1, "Split Screed Using custom color carindex: %d\n", i);
          }
        }
        else if ( *(_DWORD *)&v32[4 * i + 324] == dword_7C4D24 )
        {
          v27 = sub_4730C0();
          v28 = sub_473180(v27, 0);
          if ( v29 == v28 || *v38 == 42 || *v38 == 24 )
          {
            v35 = 99;
            sub_44F140(11, 1, "Using custom color carindex: %d\n", i);
          }
        }
        else if ( *v38 == 42 || *v38 == 24 )
        {
          v35 = 99;
        }
        sub_412A00(v32, v30, v37++, v35, *(_DWORD *)&v32[4 * i + 324]);
      }
    }
  }
}
