int __usercall sub_4043A0@<eax>(_DWORD *a1@<eax>, int a2@<ecx>)
{
  int v2; // eax
  int v3; // eax
  int v4; // eax
  int v5; // eax
  int v6; // eax
  int v7; // eax
  int v8; // eax
  int v9; // eax
  int v10; // eax
  int v11; // eax
  int i; // [esp+4h] [ebp-18h]
  int v15; // [esp+8h] [ebp-14h]
  int v16; // [esp+14h] [ebp-8h]
  int v17; // [esp+18h] [ebp-4h]

  v17 = a1[477];
  v16 = *(_DWORD *)(v17 + 8);
  if ( *(int *)(v16 + 8) <= 1 )
  {
    v15 = *(_DWORD *)(v16 + 4);
  }
  else
  {
    a2 = 0;
    for ( i = 0; ; ++i )
    {
      if ( i >= *(_DWORD *)(v16 + 8) )
        goto LABEL_36;
      if ( *(_DWORD **)(v16 + 4 * i + 12) == a1 )
        break;
    }
    if ( dword_7C4CF0 != 0 )
      v2 = -1;
    else
      v2 = 1;
    if ( 4 * i * v2 < 0 )
    {
      if ( dword_7C4CF0 != 0 )
        v7 = -1;
      else
        v7 = 1;
      if ( v7 * 4 * i + *(_DWORD *)(v16 + 4) >= 0 )
      {
        if ( dword_7C4CF0 != 0 )
          v9 = -1;
        else
          v9 = 1;
        v5 = *(_DWORD *)(v16 + 4) + 4 * i * v9;
        goto LABEL_34;
      }
      if ( dword_7C4CF0 != 0 )
        v8 = -1;
      else
        v8 = 1;
      v15 = dword_65A9D0 + *(_DWORD *)(v16 + 4) + 4 * i * v8;
    }
    else
    {
      if ( dword_7C4CF0 != 0 )
        v3 = -1;
      else
        v3 = 1;
      if ( v3 * 4 * i + *(_DWORD *)(v16 + 4) >= dword_65A9D0 )
      {
        if ( dword_7C4CF0 != 0 )
          v4 = -1;
        else
          v4 = 1;
        v5 = v4 * 4 * i + *(_DWORD *)(v16 + 4) - dword_65A9D0;
LABEL_34:
        LOWORD(v15) = v5;
        goto LABEL_36;
      }
      if ( dword_7C4CF0 != 0 )
        v6 = -1;
      else
        v6 = 1;
      v15 = v6 * 4 * i + *(_DWORD *)(v16 + 4);
    }
  }
LABEL_36:
  *(_WORD *)(v17 + 2) = v15;
  *(_WORD *)(v17 + 4) = 3;
  if ( sub_404360((int)a1, a2) == 0 )
    return 0;
  if ( dword_7C4CF0 != (a1[362] & 0x200) )
    sub_4E9D20();
  v10 = sub_4E9D20() <= 0 ? -sub_4E9D20() : sub_4E9D20();
  if ( v10 > 175
    && v10 < 270
    && (v11 = 84 * a1[62] + dword_64F1A4, 7 - *(_DWORD *)(v11 + 68) <= a1[369])
    && *(_DWORD *)(v11 + 72) + 6 >= a1[369] )
  {
    return 1;
  }
  else
  {
    return 0;
  }
}
