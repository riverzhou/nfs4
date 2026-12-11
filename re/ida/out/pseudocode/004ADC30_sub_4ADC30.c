int __usercall sub_4ADC30@<eax>(int a1@<eax>, int a2@<edx>, int a3@<ecx>)
{
  int v3; // ecx
  BOOL v4; // eax
  int v5; // eax
  int v6; // edi
  int v7; // eax
  int v8; // eax
  int v9; // eax
  int v10; // ecx
  int v11; // eax
  _WORD *v12; // eax
  char v14[256]; // [esp+0h] [ebp-158h] BYREF
  int v15; // [esp+100h] [ebp-58h]
  int v16; // [esp+104h] [ebp-54h]
  int *v17; // [esp+108h] [ebp-50h]
  int v18; // [esp+10Ch] [ebp-4Ch]
  int v19; // [esp+110h] [ebp-48h]
  int v20; // [esp+114h] [ebp-44h]
  int v21; // [esp+118h] [ebp-40h]
  int v22; // [esp+11Ch] [ebp-3Ch]
  int v23; // [esp+120h] [ebp-38h]
  int v24; // [esp+124h] [ebp-34h]
  int v25; // [esp+128h] [ebp-30h]
  int i; // [esp+12Ch] [ebp-2Ch]
  int v27; // [esp+130h] [ebp-28h]
  int v28; // [esp+134h] [ebp-24h]
  int v29; // [esp+138h] [ebp-20h]
  BOOL v30; // [esp+13Ch] [ebp-1Ch]
  int v31; // [esp+140h] [ebp-18h]
  int v32; // [esp+144h] [ebp-14h]
  int v33; // [esp+148h] [ebp-10h]
  int v34; // [esp+14Ch] [ebp-Ch]
  int v35; // [esp+150h] [ebp-8h]
  unsigned int v36; // [esp+154h] [ebp-4h]

  v15 = a1;
  v16 = a2;
  if ( dword_825D84 != 0 && dword_661980 != 0 )
    return 0;
  v28 = v15;
  v4 = dword_7C4BEC == 0 && dword_7C4BF4 == 3 && (stricmp_(a3, aTracks_0) == 0 || stricmp_(v3, aRectrk) == 0);
  v30 = v4;
  v29 = 255;
  if ( sub_4AA050() == 0 )
    v29 = sub_4AA380();
  if ( v30 )
  {
    v27 = 35;
    v31 = sub_47F180();
    v21 = sub_47F180();
  }
  else
  {
    v27 = 15;
  }
  v19 = sub_47F250();
  v22 = sub_47F1C0();
  v18 = sub_47F320();
  if ( v18 == 0 )
    return 0;
  if ( *(_WORD *)(v28 + 100) != 0 )
    *(_BYTE *)(v28 + 8) |= 0x20u;
  else
    *(_BYTE *)(v28 + 8) &= ~0x20u;
  v23 = sub_47F2E0();
  v5 = *(int *)(v28 + 118) >> 16;
  if ( v5 > v23 )
    LOWORD(v5) = v23;
  v6 = dword_825D6C;
  *(_WORD *)(v28 + 122) = v5;
  if ( v6 != 0 && (*(_BYTE *)(v28 + 36) & 1) == 0 )
    *(_BYTE *)(v28 + 8) |= 1u;
  i = (*(int *)((char *)&unk_5B9256 + 2 * (*(int *)(v28 + 94) >> 16)) >> 16) + 140;
  sub_537820((v29 << 24) + 545221, (v29 << 24) + 545221, (v29 << 24) + 545221, (v29 << 24) + 545221);
  sub_537820((v29 << 24) + 277399, (v29 << 24) + 277399, (v29 << 24) + 277399, (v29 << 24) + 277399);
  v20 = -16032824;
  if ( (*(_BYTE *)(v28 + 8) & 1) != 0 || sub_490430() != 0 )
    v20 = v20 & 0xFFFFFF | 0x66000000;
  if ( (sub_4AA050() != 0 || sub_47ED80() != 0) && ((*(_BYTE *)(v28 + 8) & 1) == 0 || *(char *)(v28 + 11) >= 0) )
  {
    sub_4AD830(v14, v17, v18);
    v24 = (*(int *)((char *)&unk_5B9256 + 2 * (*(int *)(v28 + 94) >> 16)) >> 16) + 72;
    sub_49F990(0, v20);
  }
  if ( v16 == 0 )
  {
    if ( *(_WORD *)(v28 + 102) != 0 )
    {
      *(_WORD *)(v28 + 100) = 0;
      *(_BYTE *)(v28 + 8) &= ~0x20u;
      sub_4AD630();
      if ( v29 == 255 && (*(_BYTE *)(v28 + 8) & 1) != 0 && (*(_BYTE *)(v28 + 11) & 0x40) == 0 || sub_490430() != 0 )
        v29 = 0;
    }
    else
    {
      *(_WORD *)(v28 + 100) = 0;
      *(_BYTE *)(v28 + 8) &= ~0x20u;
      sub_4AD630();
      if ( v29 == 255 && (*(_BYTE *)(v28 + 8) & 1) != 0 && (*(_BYTE *)(v28 + 11) & 0x40) == 0 || sub_490430() != 0 )
        v29 = 0;
    }
    sub_536110((v29 << 24) + 0xFFFFFF, *(int *)(v28 + 10) >> 16);
    return 0;
  }
  if ( *(_WORD *)(v28 + 100) != 0 )
  {
    i = sub_4EC950();
    if ( i >= 0 && (*(int *)(v28 + 120) >> 16) + 1 >= i )
    {
      if ( sub_4EC990() != 0 )
      {
        i = sub_4EC950();
        if ( i + (*(int *)(v28 + 122) >> 16) != *(int *)(v28 + 116) >> 16 )
        {
          *(_WORD *)(v28 + 118) = *(_WORD *)(v28 + 124) + i;
          v9 = *(int *)(v28 + 116) >> 16;
          if ( v9 >= 0 )
          {
            if ( v9 > v23 - 1 )
              LOWORD(v9) = v23 - 1;
          }
          else
          {
            LOWORD(v9) = 0;
          }
          *(_WORD *)(v28 + 118) = v9;
        }
      }
    }
    else
    {
      v32 = dword_9E6D54;
      if ( dword_7419D8 + 16 < dword_9E6D54 )
      {
        v33 = *(int *)(v28 + 122) >> 16;
        dword_7419D8 = v32;
        if ( i >= 0 )
        {
          if ( (*(int *)(v28 + 120) >> 16) + 1 < i )
          {
            v8 = (*(int *)(v28 + 124) >> 16) + 1;
            if ( v8 >= 0 )
            {
              if ( v8 > v23 - 1 )
                LOWORD(v8) = v23 - 1;
            }
            else
            {
              LOWORD(v8) = 0;
            }
            *(_WORD *)(v28 + 126) = v8;
            *(_WORD *)(v28 + 124) = *(_WORD *)(v28 + 126) - (*(_WORD *)(v28 + 122) - 1);
          }
        }
        else
        {
          v7 = (*(int *)(v28 + 122) >> 16) - 1;
          if ( v7 >= 0 )
          {
            if ( v7 > v23 - 1 )
              LOWORD(v7) = v23 - 1;
          }
          else
          {
            LOWORD(v7) = 0;
          }
          *(_WORD *)(v28 + 124) = v7;
          *(_WORD *)(v28 + 126) = *(_WORD *)(v28 + 122) - 1 + *(_WORD *)(v28 + 124);
        }
        if ( *(int *)(v28 + 122) >> 16 != v33 )
          sub_42E0F0();
      }
    }
    if ( *(_WORD *)(v28 + 124) > *(_WORD *)(v28 + 118) )
      *(_WORD *)(v28 + 118) = *(_WORD *)(v28 + 124);
    if ( *(_WORD *)(v28 + 126) < *(_WORD *)(v28 + 118) )
      *(_WORD *)(v28 + 118) = *(_WORD *)(v28 + 126);
    sub_537820(-1072559305, -1072361156, -1072757454, -1072559305);
    v25 = (*(int *)(v28 + 36) >> 16) + 9;
    for ( i = *(int *)(v28 + 122) >> 16; *(_WORD *)(v18 + 2 * i) != 0 && *(int *)(v28 + 124) >> 16 >= i; ++i )
    {
      v34 = sub_530080(v10);
      v35 = 1;
      v36 = -15041429;
      if ( v19 != 0 )
        v35 = *(__int16 *)(v19 + 2 * i);
      if ( v22 != 0 )
        v36 = *(_DWORD *)(v22 + 4 * i) | 0xFF000000;
      if ( *(int *)(v28 + 116) >> 16 == i && v35 != 0 )
      {
        sub_537820(-2146938427, -2146938427, -2146938427, -2146938427);
        sub_49F990(0, -1);
      }
      else
      {
        if ( v35 != 0 )
          v11 = v36;
        else
          v11 = -7307136;
        sub_49F990(0, v11);
      }
      if ( v30 )
      {
        v12 = (_WORD *)(v31 + 2 * i);
        if ( (dword_8287C0 & 1) != 0 )
        {
          if ( *v12 != 0 )
            sub_536110(-1, v27 + (*(int *)(v28 + 38) >> 16) - 33);
          if ( *(_WORD *)(v21 + 2 * i) != 0 )
            sub_536110(-1, v27 + (*(int *)(v28 + 38) >> 16) - 17);
        }
        else
        {
          if ( *v12 == 2 )
            v20 = -1;
          else
            v20 = -1600085856;
          if ( *(_WORD *)(v31 + 2 * i) != 0 )
            sub_536110(v20, v27 + (*(int *)(v28 + 38) >> 16) - 33);
          if ( *(_WORD *)(v21 + 2 * i) == 2 )
            v20 = -1;
          else
            v20 = -1600085856;
          if ( *(_WORD *)(v21 + 2 * i) != 0 )
            sub_536110(v20, v27 + (*(int *)(v28 + 38) >> 16) - 17);
        }
      }
      if ( v35 != 0 && (*(_BYTE *)(v28 + 11) & 8) != 0 )
        sub_4AD680(i, *(_DWORD *)(v28 + 28), v25, (*(int *)(v28 + 38) >> 16) + (*(int *)(v28 + 40) >> 16), 0);
      v25 += 16;
    }
    i = ((*(int *)(v28 + 42) >> 16) - 30) / 2;
    if ( i > 0 )
    {
      sub_537820(-16231995, -16231995, -16231995, -16231995);
      sub_537820(-16231995, -16231995, -16115110, -16115110);
      sub_537820(-16115110, -16115110, -16231995, -16231995);
    }
    i = sub_4EC950();
    if ( *(_WORD *)(v28 + 124) != 0 )
      sub_536A10();
    sub_536A10();
    v24 = *(int *)(v28 + 10) >> 16;
    v25 = *(int *)(v28 + 12) >> 16;
    sub_536A10();
    sub_536A10();
    return 0;
  }
  else
  {
    sub_536A10();
    return 0;
  }
}
