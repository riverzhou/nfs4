int __usercall sub_419D10@<eax>(int a1@<eax>, int a2@<edx>)
{
  int result; // eax
  int v3; // eax
  int v4; // eax
  int v5; // eax
  int v6; // eax
  int v7; // eax
  int v8; // eax
  int v9; // eax
  int v10; // eax
  int v11; // eax
  _DWORD v12[20]; // [esp+0h] [ebp-70h]
  _DWORD v13[3]; // [esp+50h] [ebp-20h]
  int v14; // [esp+5Ch] [ebp-14h]
  int v15; // [esp+60h] [ebp-10h]
  int i; // [esp+64h] [ebp-Ch]
  int j; // [esp+68h] [ebp-8h]
  int k; // [esp+6Ch] [ebp-4h]

  v15 = a1;
  v14 = a2;
  v13[0] = sub_41CC80();
  v13[1] = sub_41CC80();
  v13[2] = sub_41CC80();
  v12[0] = *(_DWORD *)(v15 + 248);
  result = v12[0];
  if ( v12[0] != v14 )
  {
    for ( i = 1; i < 20; ++i )
    {
      v3 = dword_7C4CF0 != ((*(_BYTE *)(v15 + 1449) & 2) == 0) ? i : -i;
      if ( v3 < 0 )
      {
        v8 = dword_7C4CF0 != ((*(_BYTE *)(v15 + 1449) & 2) == 0) ? i : -i;
        if ( *(_DWORD *)(v15 + 248) + v8 >= 0 )
        {
          v10 = dword_7C4CF0 != ((*(_BYTE *)(v15 + 1449) & 2) == 0) ? i : -i;
          v6 = *(_DWORD *)(v15 + 248) + v10;
        }
        else
        {
          v9 = dword_7C4CF0 != ((*(_BYTE *)(v15 + 1449) & 2) == 0) ? i : -i;
          v6 = dword_65A9D0 + *(_DWORD *)(v15 + 248) + v9;
        }
      }
      else
      {
        v4 = dword_7C4CF0 != ((*(_BYTE *)(v15 + 1449) & 2) == 0) ? i : -i;
        if ( *(_DWORD *)(v15 + 248) + v4 < dword_65A9D0 )
        {
          v7 = dword_7C4CF0 != ((*(_BYTE *)(v15 + 1449) & 2) == 0) ? i : -i;
          v6 = *(_DWORD *)(v15 + 248) + v7;
        }
        else
        {
          v5 = dword_7C4CF0 != ((*(_BYTE *)(v15 + 1449) & 2) == 0) ? i : -i;
          v6 = *(_DWORD *)(v15 + 248) + v5 - dword_65A9D0;
        }
      }
      v12[i] = v6;
      if ( v12[i] == v14 )
        break;
    }
    for ( j = 0; j < 3; ++j )
    {
      if ( (*(_DWORD *)(84 * v12[0] + dword_64F1A4 + 76) & v13[j]) == 0 )
      {
        dword_5CCEA4[j] -= 200;
        if ( j != 0 )
        {
          if ( j == 2 )
            v11 = -1;
          else
            v11 = 0;
        }
        else
        {
          v11 = 1;
        }
        dword_5CCE6C = v11;
        break;
      }
      for ( k = 1; k < i; ++k )
      {
        if ( (*(_DWORD *)(dword_64F1A4 + 84 * v12[k] + 76) & v13[j]) == 0 )
        {
          dword_5CCEA4[j] -= 65;
          break;
        }
      }
    }
    if ( dword_7C4CE4 == 15
      && (*(int *)(v15 + 248) >= 1200 && *(int *)(v15 + 248) <= 1260
       || *(int *)(v15 + 248) >= 1418 && *(int *)(v15 + 248) <= 1454) )
    {
      if ( *(_DWORD *)(v15 + 1476) == 3 )
        dword_5CCEAC -= 65;
      if ( *(_DWORD *)(v15 + 1476) == 5 )
      {
        dword_5CCEAC -= 65;
        dword_5CCEA4[0] -= 65;
      }
      if ( *(_DWORD *)(v15 + 1476) == 7 )
        dword_5CCEA4[0] -= 65;
    }
    if ( (*(_BYTE *)(v15 + 504) & 1) != 0
      && dword_7C4CE4 == 10
      && dword_7C4CF0 != 0
      && *(int *)(v15 + 248) >= 521
      && *(int *)(v15 + 248) <= 540 )
    {
      if ( *(_DWORD *)(v15 + 1476) == 7 )
        dword_5CCEA4[0] -= 65;
      if ( *(_DWORD *)(v15 + 1476) == 6 )
        dword_5CCEA8 -= 65;
      if ( *(_DWORD *)(v15 + 1476) == 5 )
        dword_5CCEAC -= 65;
    }
    result = v15;
    if ( (*(_BYTE *)(v15 + 504) & 1) != 0 && dword_7C4CE4 == 16 && dword_7C4CF0 == 0 )
    {
      result = v15;
      if ( *(int *)(v15 + 248) >= 296 )
      {
        result = v15;
        if ( *(int *)(v15 + 248) <= 320 )
        {
          result = v15;
          if ( *(int *)(v15 + 1476) <= 6 )
          {
            result = v15;
            if ( *(_DWORD *)(v15 + 1476) == 6 )
              dword_5CCEAC -= 65;
          }
          else
          {
            dword_5CCEAC -= 65;
            dword_5CCEA8 -= 65;
          }
        }
      }
    }
  }
  return result;
}
