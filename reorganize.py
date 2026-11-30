import os

dirs = os.listdir(os.getcwd())

# organizing sub labs
# for dir in dirs:
#     if len(dir) > 2:
#         if dir[0] == 'L' and dir[2] == 'L':
#             try:
#                 os.mkdir("L"+dir[1])       
#             except FileExistsError:
#                 pass
#             lab_num = dir[5]
#             os.rename(dir, "L"+ dir[1] + "/"+ "q" + lab_num)


