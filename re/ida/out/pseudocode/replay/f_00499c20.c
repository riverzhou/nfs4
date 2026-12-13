// string 'viewreplay' @ 0059774e
int __usercall sub_499C20@<eax>(int a1@<eax>)
{
  void *v1; // ecx
  int v2; // ecx
  int v3; // ecx
  const char *v4; // eax
  int v5; // eax
  int v6; // ecx
  const char *v7; // eax
  char *v8; // esi
  char *v9; // edi
  char v10; // al
  char v11; // al
  int *v12; // eax
  int v13; // eax
  int v14; // eax
  int v15; // eax
  int v16; // eax
  int v17; // ecx
  int v18; // ecx
  int v19; // eax
  int v20; // ecx
  int v21; // ebx
  int v22; // ecx
  int v23; // eax
  int v24; // ecx
  int v25; // edi
  int v26; // eax
  int v27; // eax
  int v28; // ecx
  int v29; // eax
  int v30; // eax
  int v31; // edx
  const char *v33; // [esp-4h] [ebp-120h]
  const char *v34; // [esp-4h] [ebp-120h]
  _BYTE v35[256]; // [esp+0h] [ebp-11Ch] BYREF
  int v36; // [esp+100h] [ebp-1Ch]
  int v37; // [esp+104h] [ebp-18h]
  int *v38; // [esp+108h] [ebp-14h]
  int i; // [esp+10Ch] [ebp-10h]
  int v40; // [esp+110h] [ebp-Ch]
  int v41; // [esp+114h] [ebp-8h]
  int v42; // [esp+118h] [ebp-4h]

  v36 = a1;
  dword_72AF20 = sub_52C380();
  if ( dword_72AF20 == 0 )
  {
    v41 = dword_741410;
    if ( dword_741410 != 0 )
      sub_497440(v1);
    dword_741410 = 0;
  }
  v38 = sub_47EE80(v36, (int)aPgSpeech);
  if ( v38 != nullptr )
    v38[17] = (int)sub_498440;
  v38 = sub_47EE80(v36, (int)aTrackAndLaps);
  if ( v38 != nullptr )
  {
    v33 = (const char *)sub_530080(v2);
    v4 = (const char *)sub_530080(v3);
    sprintf_(byte_72AE20, "%d %s %s", dword_7C4CEC, v4, v33);
    if ( sub_52C4F0() != 0 && (dword_7C4BF4 == 1 || dword_7C4BF4 == 2) )
    {
      if ( dword_7C4BF4 == 1 )
        v5 = dword_5B9D8C[42 * dword_7C4C9C + 7 * *(__int16 *)byte_7C4C3A];
      else
        v5 = dword_5B9F84[49 * dword_7C4C9C + 7 * (*(int *)((char *)&dword_7C4BF4 + 2) >> 16)];
      v40 = v5;
      v34 = (const char *)sub_530080(dword_7C4BF4);
      v7 = (const char *)sub_530080(v6);
      sprintf_(v35, " (%s: %s)", v7, v34);
      v8 = v35;
      v9 = &byte_72AE20[strlen(byte_72AE20)];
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
    }
    v38[22] = (int)byte_72AE20;
  }
  dword_72B35C = (int)sub_47EE80(v36, (int)aHpRecordsSheet);
  dword_72B360 = (int)sub_47EE80(v36, (int)aRecordsSheet);
  dword_72B350 = (int)sub_47EE80(v36, (int)aRacesummaryShe);
  dword_72B364 = (int)sub_47EE80(v36, (int)aTournamentShee);
  dword_72B368 = (int)sub_47EE80(v36, (int)aCopSheet);
  dword_72B354 = (int)sub_47EE80(v36, (int)aToggleSheets);
  dword_72B354 = (int)sub_47EE80(v36, (int)aToggleSheets_0);
  dword_72B358 = (int)sub_47EE80(v36, (int)aToggleCascade);
  v12 = sub_47EE80(v36, (int)aPerformanceShe);
  dword_72B36C = (int)v12;
  if ( dword_72B350 != 0
    && dword_72B354 != 0
    && dword_72B358 != 0
    && dword_72B360 != 0
    && dword_72B35C != 0
    && dword_72B364 != 0
    && dword_72B368 != 0
    && v12 != nullptr )
  {
    *(_DWORD *)(dword_72B354 + 132) = sub_497D90;
    *((_WORD *)v12 + 118) = 3;
    *((_WORD *)v12 + 119) = 680;
    v12[29] = (int)sub_498530;
    v13 = dword_72B360;
    *(_WORD *)(dword_72B360 + 236) = 3;
    *(_WORD *)(v13 + 238) = 680;
    *(_DWORD *)(v13 + 116) = sub_49B540;
    sub_49BD90();
    v14 = dword_72B35C;
    *(_WORD *)(dword_72B35C + 236) = 3;
    *(_WORD *)(v14 + 238) = 680;
    *(_DWORD *)(v14 + 116) = sub_49AFA0;
    LOWORD(dword_72B3F0) = sub_534620();
    HIWORD(dword_72B3F0) = sub_534620();
    v15 = dword_72B350;
    *(_WORD *)(dword_72B350 + 166) = 3;
    *(_WORD *)(v15 + 168) = 680;
    v16 = dword_72B364;
    *(_WORD *)(dword_72B364 + 236) = 3;
    *(_WORD *)(v16 + 238) = 680;
    *(_DWORD *)(v16 + 116) = sub_4991A0;
    *(_WORD *)(v16 + 234) = 2;
    sub_4A5700(v17, 4);
    v37 = (*(int (**)(void))(dword_72B364 + 116))();
    for ( i = 0; i < dword_741404; ++i )
    {
      v42 = sub_4A5850(0, i);
      v18 = v42;
      if ( v42 == 0 )
        break;
      if ( (dword_7C4D24 == *(_DWORD *)(v42 + 488) || dword_7C4BEC == 1 && *(_DWORD *)(v42 + 488) == 1) && i >= v37 )
      {
        *(_WORD *)(dword_72B364 + 232) = i - v37 + 1;
        break;
      }
    }
    v19 = dword_72B368;
    *(_WORD *)(dword_72B368 + 236) = 3;
    *(_WORD *)(v19 + 238) = 680;
    *(_DWORD *)(v19 + 116) = sub_498BC0;
    if ( (unsigned int)dword_7C4BF4 < 3 )
    {
      if ( dword_7C4BF4 == 1 )
      {
        sub_548660(v18, &unk_5B8254);
        dword_72AF24 = 3;
        goto LABEL_44;
      }
    }
    else
    {
      if ( (unsigned int)dword_7C4BF4 <= 3 )
      {
        sub_548660(v18, &unk_5B8254);
        dword_72AF24 = 0;
        if ( dword_7C4BEC != 0 || dword_7C4CA4 != 1 )
        {
          *(_BYTE *)(dword_72B358 + 8) |= 0x81u;
          *(_BYTE *)(dword_72B354 + 8) |= 0x81u;
        }
        else
        {
          *(_BYTE *)(dword_72B358 + 8) &= 0x7Eu;
          *(_BYTE *)(dword_72B354 + 8) &= 0x7Eu;
        }
        goto LABEL_44;
      }
      if ( dword_7C4BF4 == 4 )
      {
        sub_548660(3, &unk_5B8254);
        dword_72AF24 = v20;
LABEL_44:
        v38 = sub_47EE80(v36, (int)aViewreplay);
        if ( v38 != nullptr )
        {
          v21 = dword_7C4BE8;
          *((_BYTE *)v38 + 8) &= 0x7Eu;
          if ( v21 != 0 )
          {
            if ( dword_7C4BEC <= 1 )
              v38[33] = (int)sub_497CF0;
            else
              *((_BYTE *)v38 + 8) |= 0x81u;
          }
          else
          {
            *((_BYTE *)v38 + 8) |= 1u;
          }
        }
        v38 = sub_47EE80(v36, (int)aSavereplay);
        if ( v38 != nullptr )
        {
          *((_BYTE *)v38 + 8) &= 0x7Eu;
          if ( dword_7C4BE8 != 0 )
          {
            if ( sub_52C4A0() != 0 )
            {
              v38[33] = (int)sub_497C90;
            }
            else if ( dword_7C4BEC > 1 && dword_7C4D40 != 0 )
            {
              *((_BYTE *)v38 + 8) |= 0x81u;
            }
            else
            {
              v38[33] = (int)sub_497C60;
            }
          }
          else
          {
            *((_BYTE *)v38 + 8) |= 1u;
          }
        }
        v38 = sub_47EE80(v36, (int)aRacenow_4);
        if ( v38 != nullptr )
        {
          if ( sub_52C4F0() == 0 )
          {
            LOBYTE(v22) = *((_BYTE *)v38 + 8) | 1;
            dword_7C4D3C = 0;
            *((_BYTE *)v38 + 8) = v22;
          }
          v23 = sub_530080(v22);
          v25 = dword_7C4BF4;
          v38[23] = v23;
          if ( v25 == 2 )
          {
            v26 = sub_530080(v24);
            v38[23] = v26;
          }
          if ( dword_7C4BF4 == 1 )
          {
            v27 = sub_530080(v24);
            v38[23] = v27;
          }
        }
        v38 = sub_47EE80(v36, (int)aSaveGhost);
        if ( v38 != nullptr )
        {
          if ( dword_7C4BF4 == 3 )
          {
            *((_BYTE *)v38 + 8) |= 0x81u;
          }
          else if ( dword_7C4BE8 == 0 || dword_7C4BEC != 0 || dword_7C4BF4 == 1 || dword_7C4BF4 == 2 )
          {
            *((_BYTE *)v38 + 8) |= 1u;
          }
          else
          {
            v38[33] = (int)sub_497990;
            *((_BYTE *)v38 + 8) &= ~1u;
          }
        }
        v38 = sub_47EE80(v36, (int)aSaveTourny);
        if ( v38 != nullptr )
        {
          if ( dword_7C4BF4 == 1 && dword_7C4BEC <= 1 )
          {
            v38[33] = (int)sub_497960;
            *((_BYTE *)v38 + 8) &= 0x7Eu;
            if ( sub_52C4F0() == 0 )
              *((_BYTE *)v38 + 8) |= 1u;
          }
          else
          {
            *((_BYTE *)v38 + 8) |= 0x81u;
          }
        }
        v38 = sub_47EE80(v36, (int)aSaveKo);
        if ( v38 != nullptr )
        {
          if ( dword_7C4BF4 == 2 && dword_7C4BEC <= 1 )
          {
            v38[33] = (int)sub_497930;
            *((_BYTE *)v38 + 8) &= 0x7Eu;
            if ( sub_52C4F0() == 0 )
              *((_BYTE *)v38 + 8) |= 1u;
          }
          else
          {
            *((_BYTE *)v38 + 8) |= 0x81u;
          }
        }
        v38 = sub_47EE80(v36, (int)aMainMenu);
        if ( v38 != nullptr )
        {
          if ( dword_7C4BEC <= 1 )
            v38[33] = (int)sub_497B30;
          else
            v38[33] = (int)sub_497BA0;
          v29 = sub_530080(v28);
          v38[23] = v29;
        }
        v38 = sub_47EE80(v36, (int)aQuit);
        if ( v38 != nullptr )
          v38[33] = (int)sub_497C40;
        v30 = sub_492550();
        v38 = sub_47EE80(v30, v31);
        if ( v38 != nullptr )
          *((_BYTE *)v38 + 8) &= 0x7Eu;
        return 0;
      }
    }
    sub_548660(v18, &unk_5B8254);
    dword_72AF24 = 0;
    goto LABEL_44;
  }
  return 0;
}
