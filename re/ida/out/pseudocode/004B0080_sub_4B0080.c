int __usercall sub_4B0080@<eax>(int a1@<eax>, int a2@<edx>, int a3@<ecx>)
{
  int v3; // ecx
  BOOL v4; // eax
  int result; // eax
  int v6; // ecx
  int v7; // eax
  int v8; // eax
  int v9; // eax
  int v10; // eax
  int v11; // ecx
  int v12; // eax
  _WORD *v13; // eax
  int v14; // ecx
  int v15; // ecx
  int v16; // ecx
  int v17; // ecx
  int v18; // ecx
  int v19; // ecx
  int v20; // ecx
  int v21; // ecx
  int v22; // ecx
  int v23; // [esp-4h] [ebp-2h]
  int *v26; // [esp+8h] [ebp+Ah]
  int v27; // [esp+Ch] [ebp+Eh]
  int v28; // [esp+Ch] [ebp+Eh]
  int v29; // [esp+Ch] [ebp+Eh]
  unsigned int v30; // [esp+Ch] [ebp+Eh]
  int v31; // [esp+10h] [ebp+12h]
  int v32; // [esp+14h] [ebp+16h]
  int v33; // [esp+18h] [ebp+1Ah]
  int v34; // [esp+1Ch] [ebp+1Eh]
  int v35; // [esp+20h] [ebp+22h]
  int v36; // [esp+24h] [ebp+26h]
  int v37; // [esp+30h] [ebp+32h]
  int v38; // [esp+34h] [ebp+36h]
  int v39; // [esp+44h] [ebp+46h]
  int i; // [esp+44h] [ebp+46h]
  int v41; // [esp+44h] [ebp+46h]
  int v43; // [esp+4Ch] [ebp+4Eh] BYREF
  BOOL v44; // [esp+50h] [ebp+52h]
  int v45; // [esp+54h] [ebp+56h]
  int v46; // [esp+58h] [ebp+5Ah]
  int v47; // [esp+5Ch] [ebp+5Eh]
  int v48; // [esp+60h] [ebp+62h]
  int v49; // [esp+64h] [ebp+66h]
  int v50; // [esp+68h] [ebp+6Ah]
  int v51; // [esp+6Ch] [ebp+6Eh]
  int v52; // [esp+70h] [ebp+72h]
  int v53; // [esp+74h] [ebp+76h]
  int v54; // [esp+78h] [ebp+7Ah]
  int v55; // [esp+7Ch] [ebp+7Eh]

  if ( dword_825D84 != 0 && dword_661980 != 0 )
    return 0;
  v4 = dword_7C4BEC == 0 && dword_7C4BF4 == 3 && (stricmp_(a3, aTracks_2) == 0 || stricmp_(v3, aRectrk_1) == 0);
  v44 = v4;
  if ( v4 )
  {
    v45 = 35;
    v33 = sub_47F180();
    v34 = sub_47F180();
  }
  else
  {
    v45 = 15;
  }
  v32 = sub_47F250();
  v35 = sub_47F1C0();
  result = sub_47F320(a1);
  v31 = result;
  if ( result != 0 )
  {
    if ( v26 == nullptr )
    {
      v43 = *(int *)(a1 + 116) >> 16;
      v26 = &v43;
    }
    if ( v26 != nullptr )
      *(_WORD *)(a1 + 118) = *(_WORD *)v26;
    if ( *(_WORD *)(a1 + 96) != 0 )
      *(_BYTE *)(a1 + 8) |= 0x20u;
    else
      *(_BYTE *)(a1 + 8) &= ~0x20u;
    if ( (*(_BYTE *)(a1 + 11) & 0x10) != 0 )
      v54 = 140;
    else
      v54 = 226;
    v55 = 0;
    v36 = sub_47F2E0();
    v7 = *(int *)(a1 + 118) >> 16;
    if ( v7 > v36 )
      LOWORD(v7) = v36;
    *(_WORD *)(a1 + 122) = v7;
    if ( *(_WORD *)(a1 + 96) != 0 )
    {
      v39 = sub_4EC950();
      if ( v39 >= 0 && *(int *)(a1 + 120) >> 16 > v39 )
      {
        if ( sub_4EC990() != 0 && (*(int *)(a1 + 122) >> 16) + v39 != *(int *)(a1 + 116) >> 16 )
        {
          *(_WORD *)(a1 + 118) = *(_WORD *)(a1 + 124) + v39;
          v10 = *(int *)(a1 + 116) >> 16;
          if ( v10 >= 0 )
          {
            if ( v10 > v36 - 1 )
              LOWORD(v10) = v36 - 1;
          }
          else
          {
            LOWORD(v10) = 0;
          }
          *(_WORD *)(a1 + 118) = v10;
        }
      }
      else
      {
        v46 = dword_9E6D54;
        if ( dword_7419DC + 16 < dword_9E6D54 )
        {
          v47 = *(int *)(a1 + 122) >> 16;
          dword_7419DC = v46;
          if ( v39 >= 0 )
          {
            if ( *(int *)(a1 + 120) >> 16 <= v39 )
            {
              v9 = (*(int *)(a1 + 124) >> 16) + 1;
              if ( v9 >= 0 )
              {
                if ( v9 > v36 - 1 )
                  LOWORD(v9) = v36 - 1;
              }
              else
              {
                LOWORD(v9) = 0;
              }
              *(_WORD *)(a1 + 126) = v9;
              *(_WORD *)(a1 + 124) = *(_WORD *)(a1 + 126) - (*(_WORD *)(a1 + 122) - 1);
            }
          }
          else
          {
            v8 = (*(int *)(a1 + 122) >> 16) - 1;
            if ( v8 >= 0 )
            {
              if ( v8 > v36 - 1 )
                LOWORD(v8) = v36 - 1;
            }
            else
            {
              LOWORD(v8) = 0;
            }
            *(_WORD *)(a1 + 124) = v8;
            *(_WORD *)(a1 + 126) = *(_WORD *)(a1 + 122) - 1 + *(_WORD *)(a1 + 124);
          }
          if ( *(int *)(a1 + 122) >> 16 != v47 )
            sub_42E0F0();
        }
      }
      if ( *(_WORD *)(a1 + 124) > *(_WORD *)(a1 + 118) )
        *(_WORD *)(a1 + 118) = *(_WORD *)(a1 + 124);
      if ( *(_WORD *)(a1 + 126) < *(_WORD *)(a1 + 118) )
        *(_WORD *)(a1 + 118) = *(_WORD *)(a1 + 126);
      sub_537820(-1072559305, -1072361156, -1072757454, -1072559305);
      v38 = *(int *)(a1 + 36) >> 16;
      for ( i = *(int *)(a1 + 122) >> 16; *(_WORD *)(v31 + 2 * i) != 0 && *(int *)(a1 + 124) >> 16 >= i; ++i )
      {
        v48 = sub_530080(v11);
        v49 = 1;
        v50 = -13305387;
        if ( v32 != 0 )
          v49 = *(__int16 *)(v32 + 2 * i);
        if ( v35 != 0 )
          v50 = *(_DWORD *)(v35 + 4 * i);
        v50 |= 0xFF000000;
        if ( *(int *)(a1 + 116) >> 16 == i && v49 != 0 )
        {
          sub_537820(-2146938427, -2146938427, -2146938427, -2146938427);
          v23 = -1;
        }
        else
        {
          if ( v49 != 0 )
            v12 = v50;
          else
            v12 = -7307136;
          v23 = v12;
        }
        sub_49F990(0, v23);
        if ( v44 )
        {
          v13 = (_WORD *)(v33 + 2 * i);
          if ( (dword_8287C0 & 1) != 0 )
          {
            if ( *v13 != 0 )
              sub_536110(-1, v45 + (*(int *)(a1 + 38) >> 16) - 33);
            if ( *(_WORD *)(v34 + 2 * i) != 0 )
              sub_536110(-1, v45 + (*(int *)(a1 + 38) >> 16) - 17);
          }
          else
          {
            if ( *v13 == 2 )
              v51 = -1;
            else
              v51 = -1600085856;
            if ( *(_WORD *)(v33 + 2 * i) != 0 )
              sub_536110(v51, v45 + (*(int *)(a1 + 38) >> 16) - 33);
            if ( *(_WORD *)(v34 + 2 * i) == 2 )
              v51 = -1;
            else
              v51 = -1600085856;
            if ( *(_WORD *)(v34 + 2 * i) != 0 )
              sub_536110(v51, v45 + (*(int *)(a1 + 38) >> 16) - 17);
          }
        }
        if ( v49 != 0 && (*(_BYTE *)(a1 + 11) & 8) != 0 )
          sub_4AD680(i, *(_DWORD *)(a1 + 28), v38, (*(int *)(a1 + 38) >> 16) + (*(int *)(a1 + 40) >> 16), 1);
        v38 += 16;
      }
      if ( ((*(int *)(a1 + 42) >> 16) - 30) / 2 > 0 )
      {
        sub_537820(-16231995, -16231995, -16231995, -16231995);
        sub_537820(-16231995, -16231995, -16115110, -16115110);
        sub_537820(-16115110, -16115110, -16231995, -16231995);
      }
      sub_4EC950();
      if ( *(_WORD *)(a1 + 124) != 0 )
        ((void (*)(void))sub_536A10)();
      ((void (*)(void))sub_536A10)();
    }
    else
    {
      *(_DWORD *)(a1 + 92) = sub_530080(v6);
      *(_WORD *)(a1 + 118) = *(_WORD *)v26;
    }
    v37 = *(int *)(a1 + 10) >> 16;
    if ( a2 != 0 )
    {
      v52 = sub_4AB620();
      sub_4AB5B0();
      ((void (*)(void))sub_536A10)();
      if ( *(_WORD *)(a1 + 102) != 0 && (unsigned __int8)sub_480190() == 0 && (dword_8287C0 & 1) == 0 )
        sub_536110(v52, v37 - 2);
    }
    ((void (*)(void))sub_536A10)();
    sub_49F4B0();
    if ( v31 != 0 )
    {
      v53 = -1;
      if ( stricmp_(v14, aOwned_1) == 0 )
        v53 = dword_7C4B40;
      if ( stricmp_(v15, aCircshowroom_0) == 0 )
        v53 = *v26;
      if ( stricmp_(v16, aCars_2) == 0 )
        v53 = *v26;
      if ( stricmp_(v17, aCar2_2) == 0 )
        v53 = *v26;
      if ( stricmp_(v18, aCarcompare1) == 0 )
        v53 = *v26;
      if ( stricmp_(v19, aCarcompare2) == 0 )
        v53 = *v26;
      if ( stricmp_(v20, aOpcars_4) == 0 && *v26 >= 5 )
        v53 = *v26 - 5;
      if ( v53 == -1 )
      {
        if ( stricmp_(v21, aTracks_3) == 0 || stricmp_(v22, aRectrk_2) == 0 )
        {
          sub_49F4B0();
          sub_49DBA0(0.30000001);
          sub_530080(0);
          sub_49F990(1, -16032824);
          sub_49DBA0(0.0);
          if ( v44 )
          {
            v41 = *v26;
            if ( *(_WORD *)(v33 + 2 * *v26) == 2 )
              v27 = -1;
            else
              v27 = -1600085856;
            if ( *(_WORD *)(v33 + 2 * v41) != 0 )
              sub_536110(v27, v37 + 120);
            if ( *(_WORD *)(v34 + 2 * v41) == 2 )
              v28 = -1;
            else
              v28 = -1600085856;
            if ( *(_WORD *)(v34 + 2 * v41) != 0 )
              sub_536110(v28, v37 + 136);
          }
        }
        else if ( (__int16)sub_49F240() > 200 )
        {
          sub_51A120(480, 0);
          sub_49F990(0, -16032824);
          sub_51A120(480, 0);
          return 0;
        }
      }
      else
      {
        sub_49F4B0();
        sub_49DBA0(0.30000001);
        sub_473030();
        sub_530080(0);
        sub_49F990(1, -16032824);
        sub_49DBA0(0.0);
      }
    }
    v29 = -13305387;
    if ( a2 != 0 )
      v29 = -1;
    v30 = v29 | 0xFF000000;
    if ( (*(_BYTE *)(a1 + 8) & 1) != 0 )
      v30 = v30 & 0xFFFFFF | 0x66000000;
    sub_49F990(3, v30);
    if ( *(_WORD *)(a1 + 96) != 0 )
      sub_536A10(*(int *)(a1 + 38) >> 16, (*(int *)(a1 + 38) >> 16) + (*(int *)(a1 + 40) >> 16) - 6);
    return 0;
  }
  return result;
}
