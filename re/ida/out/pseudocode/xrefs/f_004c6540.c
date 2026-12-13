int __userpurge sub_4C6540@<eax>(int *a1@<eax>, int *a2@<edx>, int a3@<ecx>, int a4@<ebx>, int a5)
{
  _DWORD v6[3]; // [esp+0h] [ebp-30h] BYREF
  _DWORD v7[3]; // [esp+Ch] [ebp-24h] BYREF
  _BYTE v8[8]; // [esp+18h] [ebp-18h] BYREF
  int v9; // [esp+20h] [ebp-10h]
  int v10; // [esp+24h] [ebp-Ch]
  int *v11; // [esp+28h] [ebp-8h]
  int *v12; // [esp+2Ch] [ebp-4h]

  v11 = a1;
  v12 = a2;
  v9 = a4;
  v10 = a3;
  sub_4C6380(a1, v7);
  sub_4C6380(v12, v6);
  sub_506490(v9, v8, v10);
  return sub_506720(v6[0], v6[1]);
}
