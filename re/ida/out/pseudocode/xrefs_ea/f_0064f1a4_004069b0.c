_DWORD *__userpurge sub_4069B0@<eax>(int a1@<eax>, int a2@<ecx>, _DWORD *a3@<esi>, float a4)
{
  int v4; // eax
  int v5; // eax
  int v6; // eax
  int v7; // eax
  int v8; // eax
  int v9; // eax
  int v10; // eax
  _DWORD *v11; // esi
  _DWORD *v12; // edi
  int v14; // [esp+0h] [ebp-34h] BYREF
  int v15; // [esp+4h] [ebp-30h]
  int v16; // [esp+8h] [ebp-2Ch]
  int v17; // [esp+10h] [ebp-24h]
  int v18; // [esp+14h] [ebp-20h]
  _DWORD v19[4]; // [esp+18h] [ebp-1Ch] BYREF
  int v20; // [esp+28h] [ebp-Ch]
  _DWORD *v21; // [esp+30h] [ebp-4h]

  v21 = a3;
  v20 = a1;
  v14 = unk_5CBC50;
  v15 = unk_5CBC54;
  v16 = unk_5CBC58;
  if ( *(_DWORD *)(a1 + 668) != 0 )
  {
    if ( dword_7C4CF0 != ((*(_BYTE *)(*(_DWORD *)(v20 + 668) + 1449) & 2) == 0) )
    {
      v4 = *(_DWORD *)(v20 + 668);
      if ( *(_DWORD *)(v4 + 248) + 15 < dword_65A9D0 )
      {
        if ( dword_7C4CF0 != ((*(_BYTE *)(v4 + 1449) & 2) == 0) )
          v7 = 15;
        else
          v7 = -15;
        v6 = *(_DWORD *)(*(_DWORD *)(v20 + 668) + 248) + v7;
      }
      else
      {
        if ( dword_7C4CF0 != ((*(_BYTE *)(v4 + 1449) & 2) == 0) )
          v5 = 15;
        else
          v5 = -15;
        v6 = *(_DWORD *)(*(_DWORD *)(v20 + 668) + 248) + v5 - dword_65A9D0;
      }
    }
    else
    {
      v8 = *(_DWORD *)(v20 + 668);
      if ( *(_DWORD *)(v8 + 248) - 15 >= 0 )
      {
        if ( dword_7C4CF0 != ((*(_BYTE *)(v8 + 1449) & 2) == 0) )
          v10 = 15;
        else
          v10 = -15;
        v6 = *(_DWORD *)(*(_DWORD *)(v20 + 668) + 248) + v10;
      }
      else
      {
        if ( dword_7C4CF0 != ((*(_BYTE *)(v8 + 1449) & 2) == 0) )
          v9 = 15;
        else
          v9 = -15;
        v6 = dword_65A9D0 + *(_DWORD *)(*(_DWORD *)(v20 + 668) + 248) + v9;
      }
    }
    v19[3] = v6;
    v11 = (_DWORD *)(84 * v6 + dword_64F1A4);
    v19[0] = *v11++;
    v19[1] = *v11;
    v19[2] = v11[1];
    sub_546ED0(&v14, v19);
  }
  _CHP(a2);
  v17 = v15;
  v18 = v16;
  v12 = v21;
  *v21 = v14;
  *++v12 = v17;
  v12[1] = v18;
  return v21;
}
