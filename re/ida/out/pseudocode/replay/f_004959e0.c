// string 'SAVE_REPLAY' @ 00597457
int __usercall sub_4959E0@<eax>(int a1@<eax>)
{
  int v1; // ecx
  int v2; // ecx
  char *v3; // edi
  char *v4; // esi
  char v5; // al
  char v6; // al
  char *v7; // esi
  unsigned int v8; // kr04_4
  char *v9; // edi
  char v10; // al
  char v11; // al
  char *v12; // esi
  char *v13; // edi
  char v14; // al
  char v15; // al
  char *v16; // edi
  char *v17; // esi
  char v18; // al
  char v19; // al
  char *v20; // esi
  unsigned int v21; // kr0C_4
  char *v22; // edi
  char v23; // al
  char v24; // al
  char *v25; // esi
  char *v26; // edi
  char v27; // al
  char v28; // al
  char *v29; // edi
  char *v30; // esi
  char v31; // al
  char v32; // al
  char *v33; // esi
  unsigned int v34; // kr14_4
  char *v35; // edi
  char v36; // al
  char v37; // al
  char *v38; // esi
  char *v39; // edi
  char v40; // al
  char v41; // al
  char *v42; // edi
  char *v43; // esi
  char v44; // al
  char v45; // al
  char *v46; // esi
  unsigned int v47; // kr1C_4
  char *v48; // edi
  char v49; // al
  char v50; // al
  char *v51; // esi
  char *v52; // edi
  char v53; // al
  char v54; // al
  char *v55; // edi
  char *v56; // esi
  char v57; // al
  char v58; // al
  char *v59; // esi
  unsigned int v60; // kr24_4
  char *v61; // edi
  char v62; // al
  char v63; // al
  char *v64; // esi
  char *v65; // edi
  char v66; // al
  char v67; // al
  char *v68; // edi
  char *v69; // esi
  char v70; // al
  char v71; // al
  int v72; // ebx
  int *v75; // [esp+4h] [ebp-Ch]
  int *v76; // [esp+4h] [ebp-Ch]
  int *v77; // [esp+4h] [ebp-Ch]
  int *v78; // [esp+4h] [ebp-Ch]
  int *v79; // [esp+4h] [ebp-Ch]
  int *v80; // [esp+4h] [ebp-Ch]
  int *v81; // [esp+4h] [ebp-Ch]
  int *v82; // [esp+4h] [ebp-Ch]
  int *v83; // [esp+4h] [ebp-Ch]
  int *v84; // [esp+4h] [ebp-Ch]
  int *v85; // [esp+4h] [ebp-Ch]
  int *v86; // [esp+4h] [ebp-Ch]
  int *v87; // [esp+4h] [ebp-Ch]
  int v88; // [esp+8h] [ebp-8h] BYREF
  int v89; // [esp+Ch] [ebp-4h]

  v88 = 0;
  v89 = 0;
  sub_49DD00(0.60000002);
  v75 = sub_47EE80(a1, (int)aSaveGame);
  if ( dword_7C4BEC != 1 )
    *((_WORD *)v75 + 7) = 290;
  if ( dword_7C4BEC <= 1 && dword_7C4BE4 == 0 && (dword_7C4BF4 == 1 || dword_7C4BF4 == 2) )
  {
    *((_BYTE *)v75 + 8) &= 0x7Eu;
    v75[23] = sub_530080(v1);
    v75[33] = (int)sub_495880;
  }
  else
  {
    *((_BYTE *)v75 + 8) |= 0x81u;
  }
  v76 = sub_47EE80(a1, (int)aSaveReplay);
  if ( dword_7C4BEC != 1 )
    *((_WORD *)v76 + 7) = 260;
  if ( sub_513030() != 0 )
  {
    *((_BYTE *)v76 + 8) &= ~1u;
    v76[33] = (int)sub_495840;
  }
  else
  {
    *((_BYTE *)v76 + 8) |= 1u;
  }
  v77 = sub_47EE80(a1, (int)aPstitle);
  if ( dword_7C4BF4 != 0 )
  {
    switch ( dword_7C4BF4 )
    {
      case 1:
        v16 = byte_729D78;
        v17 = (char *)sub_530080(v2);
        do
        {
          v18 = *v17;
          *v16 = *v17;
          if ( v18 == 0 )
            break;
          v19 = v17[1];
          v17 += 2;
          v16[1] = v19;
          v16 += 2;
        }
        while ( v19 != 0 );
        v20 = asc_59746F;
        v21 = strlen(byte_729D78) + 1;
        v22 = &byte_729D78[v21 - 1];
        do
        {
          v23 = *v20;
          *v22 = *v20;
          if ( v23 == 0 )
            break;
          v24 = v20[1];
          v20 += 2;
          v22[1] = v24;
          v22 += 2;
        }
        while ( v24 != 0 );
        v25 = (char *)sub_530080(~v21);
        v26 = &byte_729D78[strlen(byte_729D78)];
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
        break;
      case 2:
        v29 = byte_729D78;
        v30 = (char *)sub_530080(v2);
        do
        {
          v31 = *v30;
          *v29 = *v30;
          if ( v31 == 0 )
            break;
          v32 = v30[1];
          v30 += 2;
          v29[1] = v32;
          v29 += 2;
        }
        while ( v32 != 0 );
        v33 = asc_597473;
        v34 = strlen(byte_729D78) + 1;
        v35 = &byte_729D78[v34 - 1];
        do
        {
          v36 = *v33;
          *v35 = *v33;
          if ( v36 == 0 )
            break;
          v37 = v33[1];
          v33 += 2;
          v35[1] = v37;
          v35 += 2;
        }
        while ( v37 != 0 );
        v38 = (char *)sub_530080(~v34);
        v39 = &byte_729D78[strlen(byte_729D78)];
        do
        {
          v40 = *v38;
          *v39 = *v38;
          if ( v40 == 0 )
            break;
          v41 = v38[1];
          v38 += 2;
          v39[1] = v41;
          v39 += 2;
        }
        while ( v41 != 0 );
        break;
      case 3:
        v42 = byte_729D78;
        v43 = (char *)sub_530080(v2);
        do
        {
          v44 = *v43;
          *v42 = *v43;
          if ( v44 == 0 )
            break;
          v45 = v43[1];
          v43 += 2;
          v42[1] = v45;
          v42 += 2;
        }
        while ( v45 != 0 );
        v46 = asc_597477;
        v47 = strlen(byte_729D78) + 1;
        v48 = &byte_729D78[v47 - 1];
        do
        {
          v49 = *v46;
          *v48 = *v46;
          if ( v49 == 0 )
            break;
          v50 = v46[1];
          v46 += 2;
          v48[1] = v50;
          v48 += 2;
        }
        while ( v50 != 0 );
        v51 = (char *)sub_530080(~v47);
        v52 = &byte_729D78[strlen(byte_729D78)];
        do
        {
          v53 = *v51;
          *v52 = *v51;
          if ( v53 == 0 )
            break;
          v54 = v51[1];
          v51 += 2;
          v52[1] = v54;
          v52 += 2;
        }
        while ( v54 != 0 );
        break;
      case 4:
        v55 = byte_729D78;
        v56 = (char *)sub_530080(v2);
        do
        {
          v57 = *v56;
          *v55 = *v56;
          if ( v57 == 0 )
            break;
          v58 = v56[1];
          v56 += 2;
          v55[1] = v58;
          v55 += 2;
        }
        while ( v58 != 0 );
        v59 = asc_59747B;
        v60 = strlen(byte_729D78) + 1;
        v61 = &byte_729D78[v60 - 1];
        do
        {
          v62 = *v59;
          *v61 = *v59;
          if ( v62 == 0 )
            break;
          v63 = v59[1];
          v59 += 2;
          v61[1] = v63;
          v61 += 2;
        }
        while ( v63 != 0 );
        v64 = (char *)sub_530080(~v60);
        v65 = &byte_729D78[strlen(byte_729D78)];
        do
        {
          v66 = *v64;
          *v65 = *v64;
          if ( v66 == 0 )
            break;
          v67 = v64[1];
          v64 += 2;
          v65[1] = v67;
          v65 += 2;
        }
        while ( v67 != 0 );
        break;
      default:
        v68 = byte_729D78;
        v69 = (char *)sub_530080(v2);
        do
        {
          v70 = *v69;
          *v68 = *v69;
          if ( v70 == 0 )
            break;
          v71 = v69[1];
          v69 += 2;
          v68[1] = v71;
          v68 += 2;
        }
        while ( v71 != 0 );
        break;
    }
  }
  else
  {
    v3 = byte_729D78;
    v4 = (char *)sub_530080(v2);
    do
    {
      v5 = *v4;
      *v3 = *v4;
      if ( v5 == 0 )
        break;
      v6 = v4[1];
      v4 += 2;
      v3[1] = v6;
      v3 += 2;
    }
    while ( v6 != 0 );
    v7 = asc_59746B;
    v8 = strlen(byte_729D78) + 1;
    v9 = &byte_729D78[v8 - 1];
    do
    {
      v10 = *v7;
      *v9 = *v7;
      if ( v10 == 0 )
        break;
      v11 = v7[1];
      v7 += 2;
      v9[1] = v11;
      v9 += 2;
    }
    while ( v11 != 0 );
    v12 = (char *)sub_530080(~v8);
    v13 = &byte_729D78[strlen(byte_729D78)];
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
  }
  v72 = dword_825D6C;
  v77[22] = (int)byte_729D78;
  if ( v72 != 0 )
    sub_47EE80(a1, (int)aPseQuitbutton)[24] = (int)aAd_0;
  else
    sub_47EE80(a1, (int)aPseQuitbutton_0)[33] = (int)sub_495210;
  v78 = sub_47EE80(a1, (int)aPseRestartbutt);
  if ( dword_7C4BEC > 1 && (word_82650C == 0 || dword_82651C == 2)
    || dword_7C4BE4 != 0 && dword_853B40 == 0
    || dword_7C4BF4 == 4 )
  {
    *((_BYTE *)v78 + 8) |= 0x81u;
  }
  else
  {
    v78[33] = (int)sub_495810;
    *((_BYTE *)v78 + 8) &= 0x7Eu;
  }
  v79 = sub_47EE80(a1, (int)aPseLaunchcared);
  if ( v79 != nullptr )
    *((_BYTE *)v79 + 8) |= 0x80u;
  v80 = sub_47EE80(a1, (int)aPseAituner);
  if ( v80 != nullptr )
    *((_BYTE *)v80 + 8) |= 0x80u;
  if ( dword_7C4BEC == 1 )
  {
    v81 = sub_47EE80(a1, (int)aHud);
    if ( v81 != nullptr )
      *((_BYTE *)v81 + 8) |= 0x80u;
    v82 = sub_47EE80(a1, (int)aHudP1);
    if ( v82 != nullptr )
      *((_BYTE *)v82 + 8) &= ~0x80u;
    v83 = sub_47EE80(a1, (int)aHudP2);
    if ( v83 != nullptr )
      *((_BYTE *)v83 + 8) &= ~0x80u;
  }
  else
  {
    v84 = sub_47EE80(a1, (int)aHud_0);
    if ( v84 != nullptr )
      *((_BYTE *)v84 + 8) &= ~0x80u;
    v85 = sub_47EE80(a1, (int)aHudP1_0);
    if ( v85 != nullptr )
      *((_BYTE *)v85 + 8) |= 0x80u;
    v86 = sub_47EE80(a1, (int)aHudP2_0);
    if ( v86 != nullptr )
      *((_BYTE *)v86 + 8) |= 0x80u;
  }
  v87 = sub_47EE80(a1, (int)aPsControls);
  sub_519FA0(&v88);
  if ( dword_7C4BEC == 1 && v89 < 640 )
    *((_BYTE *)v87 + 8) |= 1u;
  else
    *((_BYTE *)v87 + 8) &= ~1u;
  sub_494F70(a1);
  return 0;
}
